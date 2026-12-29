// VODKA Continued, 2026-12-26. Isolate tests sharing the renderer device and counters.
//! The engine's buffers: which bytes of the title's memory have a copy on the card (`docs/PC_RENDER.md`, "Memory").
//!
//! A buffer object of the engine's names bytes of the title's memory. Most are filled by the processor alone: once, when the object is
//! made, or between a lock and its unlock. The card gets a copy then, at the same address of its own space ([`Space`]). Memory in which both
//! are to see each other's writes at any time is shown to the card where it is, and nothing is ever copied. But only what was opened for that when it
//! was new ([`pieces`]). The dents of a car are such buffers in streamed memory: they get a copy when the engine has filled them ([`Buffers::filled`]).
use std::collections::{BTreeMap, HashMap};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use std::time::Instant;

use windows::Win32::System::Memory::{MEMORY_BASIC_INFORMATION, VirtualQuery};

use super::files;
use super::live::Live;
use super::slow::{self, On};
use super::space::{GRANULE, PAGE, Sent, Space, Wants};
use crate::system::pieces;
use crate::title::get;

/// A buffer object of the engine's as it is now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Seen {
    address: u64,
    len: u64,
    bind: u16,
    flags: u16,
}

/// Its bind bit for constants: the object then has a view record of its own.
const CONSTANTS: u16 = 4;
/// The card may write to it.
const TO_WRITE_BY_CARD: u16 = 0x80;
/// A buffer of fewer bytes is copied sooner than looked at.
const SMALL: u64 = 8 << 10;
static KNOWN: Live = Live::new("LARP_PC_KNOWN_BUFFERS");
/// What both processors use lies in the title's memory, and the card reads it there, over the bus. 1: only what the card writes itself; the rest gets
/// memory on the card, and copies whenever the title says it wrote. (For buffers made from then on.)
static IN_PLACE: Live = Live::new("LARP_PC_IN_PLACE");
/// `LARP_PC_KNOWN_PAGES=0`: what somebody else wrote is known of 64 KiB at a time, not of 4.
static PAGES: Live = Live::new("LARP_PC_KNOWN_PAGES");

/// `LARP_PC_COUNTED_LISTS=0` (live): of the lists whose length the engine knows ([`written`]) all goes, as before.
static COUNTED: Live = Live::new("LARP_PC_COUNTED_LISTS");

thread_local! {
    static WRITTEN: std::cell::Cell<Option<u64>> = const { std::cell::Cell::new(None) };
}

/// The buffer this thread unlocks next was written from its first byte on for so many, and nobody reads what lies behind them. (None: that is over.)
pub(super) fn written(bytes: Option<u64>) {
    WRITTEN.set(bytes);
}

/// What [`written`] said, which holds for one unlock.
pub(super) fn taken() -> Option<u64> {
    WRITTEN.take()
}

/// `LARP_PC_KNOWN_CHECK=1`: looks whether the card has what it is taken to have.
fn checked() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("LARP_PC_KNOWN_CHECK").is_ok_and(|v| v.trim() == "1"))
}

/// The memory flags that say it lies inside another object's bytes.
const INSIDE: u16 = 0x2040;

impl Seen {
    /// # Safety
    /// `object` is a buffer or a texture object of the engine's, alive for the call.
    unsafe fn at(object: usize) -> Seen {
        // SAFETY: the caller's.
        unsafe {
            let bind = get::<u16>(object + 0xe);
            let len = u64::from(get::<u32>(object + 8)) * u64::from(get::<u16>(object + 0xc) & 0xfff);
            let memory = get::<u64>(object + 0x18);
            Seen {
                address: if memory == 0 && bind & CONSTANTS == 0 { get::<u64>(object + 0x38) } else { memory },
                // (What programs read as constants, vertices or indices the engine makes a multiple of 16.)
                len: if bind & 7 != 0 { len.next_multiple_of(16) } else { len },
                bind,
                flags: get::<u16>(object + 0x10),
            }
        }
    }

    fn texture(&self) -> bool {
        self.flags & 0x1f80 == 0x980
    }

    /// The processor and the card see each other's writes in this memory.
    fn coherent(&self) -> bool {
        self.flags & 3 >= 2
    }
}

/// Who fills which bytes, by the engine's own word: the processor alone, or the card as well. (What nobody made a buffer of is not in here.)
#[derive(Default)]
pub(crate) struct Fillers {
    by_object: HashMap<usize, (u64, bool)>,
    by_processor: BTreeMap<(u64, usize), u64>,
    by_card: BTreeMap<(u64, usize), u64>,
    /// The most bytes a buffer of the card's ever had.
    longest: u64,
}

impl Fillers {
    pub(crate) fn made(&mut self, object: usize, address: u64, len: u64, by_card: bool) {
        self.gone(object);
        self.by_object.insert(object, (address, by_card));
        if by_card {
            self.longest = self.longest.max(len);
            self.by_card.insert((address, object), len);
        } else {
            self.by_processor.insert((address, object), len);
        }
    }

    fn gone(&mut self, object: usize) {
        if let Some((address, by_card)) = self.by_object.remove(&object) {
            if by_card { &mut self.by_card } else { &mut self.by_processor }.remove(&(address, object));
        }
    }

    fn all_gone(&mut self, address: u64, len: u64) {
        let all = (address, 0)..(address.saturating_add(len.max(1)), 0);
        let objects: Vec<usize> = self.by_processor.range(all.clone()).chain(self.by_card.range(all)).map(|((_, object), _)| *object).collect();
        objects.into_iter().for_each(|o| self.gone(o));
    }

    /// All these bytes lie in one buffer that only the processor fills, and none in one the card may write.
    pub(crate) fn processor_alone(&self, address: u64, len: u64) -> bool {
        let end = address + len.max(1);
        self.by_processor.range(..=(address, usize::MAX)).rev().take(32).any(|((a, _), n)| a + n >= end)
            && !self.by_card.range((address.saturating_sub(self.longest), 0)..(end, 0)).any(|((a, _), n)| a + n > address)
    }
}

/// Which bytes are held for which object.
#[derive(Default)]
struct Books {
    by_object: HashMap<usize, (u64, u64)>,
    by_address: BTreeMap<(u64, usize), u64>,
}

impl Books {
    fn insert(&mut self, object: usize, address: u64, len: u64) {
        self.by_object.insert(object, (address, len));
        self.by_address.insert((address, object), len);
    }
    fn remove(&mut self, object: usize) -> Option<(u64, u64)> {
        let (address, len) = self.by_object.remove(&object)?;
        self.by_address.remove(&(address, object));
        Some((address, len))
    }
}

/// See the module.
pub(crate) struct Buffers {
    space: Arc<Space>,
    books: Mutex<Books>,
    /// Those shown where they lie, by object: address and bytes.
    in_place: Mutex<HashMap<usize, (u64, u64)>>,
    /// How the engine binds each of them, and its flags, for the log: the card reads these over the bus.
    in_place_as: Mutex<HashMap<usize, [u16; 2]>>,
    /// Is told of the view record a buffer of constants was made with (the device wrote it, not the function that says so for the others).
    constants: Box<dyn Fn(usize) + Send + Sync>,
    /// Is told of bytes that the card finds somewhere else from now on ([`Space::hold`]): views of them may be there already.
    moved: Box<dyn Fn(u64, u64) + Send + Sync>,
    /// Of buffers that are written again and again what the card has, by address.
    again: Mutex<HashMap<u64, Arc<Mutex<Sent>>>>,
    /// Of counted lists what lay there at the last unlock ([`Self::look_behind`]; a test's).
    behind: Mutex<HashMap<usize, Vec<u64>>>,
    counts: Counts,
    whys: Mutex<HashMap<String, u64>>,
}

#[derive(Default)]
struct Counts {
    made: AtomicU64,
    gone: AtomicU64,
    streamed_out: AtomicU64,
    shown: AtomicU64,
    /// Coherent ones that lie beside memory of the card's: they get a copy at each unlock.
    beside: AtomicU64,
    /// Coherent ones in memory that was not opened when it was new. They get copies, too.
    streamed: AtomicU64,
    /// Those in the block of the frames' data, which is the card's memory itself.
    framed: AtomicU64,
    nowhere: AtomicU64,
    unlocks: AtomicU64,
    parts: AtomicU64,
    bytes: AtomicU64,
    filled: AtomicU64,
    microseconds: AtomicU64,
    /// Bytes copied when a buffer was made; and at an unlock without a look: of small ones, of those the card writes.
    at_making: AtomicU64,
    as_they_are: [AtomicU64; 2],
    /// Bytes of counted lists that went, and that nobody had written; pieces of 256 bytes looked at behind the ends, and those with something new.
    counted: [AtomicU64; 2],
    behind: [AtomicU64; 2],
    /// Bytes the card had already; pieces that were looked at again, and those that were others.
    spared: AtomicU64,
    looked: AtomicU64,
    other: AtomicU64,
}

/// Whether the processor may read all of the bytes, of which there are some.
///
/// The game's memory comes and goes in whole pages of ours, so a byte of each is enough. (Windows has a function that says it, but it goes over all
/// the memory round the address that is of the same kind, a page at a time: up to a millisecond, and a hundred models can arrive in one frame.)
fn readable(address: u64, len: u64) -> bool {
    let next = (address + 1).next_multiple_of(GRANULE);
    std::iter::once(address).chain((next..address + len).step_by(GRANULE as usize)).all(|at| files::copied(at, &mut [0]))
}

impl Buffers {
    pub(crate) fn new(space: Arc<Space>, constants: Box<dyn Fn(usize) + Send + Sync>, moved: Box<dyn Fn(u64, u64) + Send + Sync>) -> Buffers {
        Buffers { space, books: Mutex::default(), in_place: Mutex::default(), in_place_as: Mutex::default(), constants, moved, again: Mutex::default(), behind: Mutex::default(), counts: Counts::default(), whys: Mutex::default() }
    }

    fn in_place(&self) -> MutexGuard<'_, HashMap<usize, (u64, u64)>> {
        self.in_place.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn books(&self) -> MutexGuard<'_, Books> {
        self.books.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn why(&self, whole: &str) {
        let why = whole;
        // (Without its numbers, so that it is one reason.)
        let why = why.split(" at 0x").next().unwrap_or(why);
        let mut n = self.whys.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(c) = n.get_mut(why) {
            *c += 1;
        } else if n.len() < 50 {
            tracing::warn!(whole, "PC renderer: a buffer the card does not get (counted from here on)");
            n.insert(why.to_owned(), 1);
        }
    }

    /// What an object says, with the title's address of its memory (the processor finds the frames' data elsewhere).
    ///
    /// # Safety
    /// As [`Seen::at`].
    unsafe fn seen(&self, object: usize) -> Seen {
        // SAFETY: the caller's.
        let mut s = unsafe { Seen::at(object) };
        s.address = self.space.title_address(s.address);
        s
    }

    /// Copies the processor's bytes at `from` to where the card reads the title's `address`.
    ///
    /// # Safety
    /// `from` is readable for `len` bytes.
    unsafe fn put(&self, how: &'static str, kind: [u16; 2], address: u64, from: usize, len: u64) {
        if super::census::on() {
            // SAFETY: the caller's.
            unsafe { super::census::sent(how, kind, address, from, len, len) };
        }
        // SAFETY: the caller's.
        match unsafe { self.space.write(address, from as *const u8, len) } {
            Ok(()) => _ = self.counts.bytes.fetch_add(len, Relaxed),
            Err(why) => self.why(&why),
        }
    }

    /// The same for a buffer that is written again and again, though little in it is new: only that goes. (12/27: the engine never says which part it wrote,
    /// and of 23.5 MiB a frame 18.7 were on the card already.) `LARP_PC_KNOWN_BUFFERS=0` (live): all goes.
    ///
    /// # Safety
    /// As [`Self::put`].
    unsafe fn put_new(&self, kind: [u16; 2], marks: super::cached::Marks, address: u64, from: usize, len: u64) {
        let sent = {
            let mut again = self.again();
            // (Rows of texels have no end that takes them out of here.)
            if again.len() >= 8192 && !again.contains_key(&address) {
                again.clear();
            }
            again.entry(address).or_default().clone()
        };
        let mut sent = sent.lock().unwrap_or_else(|e| e.into_inner());
        if checked() {
            let (looked, other) = self.space.not_as_sent(marks, &mut sent, 16);
            self.counts.looked.fetch_add(looked as u64, Relaxed);
            if other != 0 {
                self.counts.other.fetch_add(other as u64, Relaxed);
                self.why(&format!("the card has something else than was sent, in a buffer of {len} bytes"));
            }
        }
        // SAFETY: the caller's.
        match unsafe { self.space.write_new(marks, address, from as *const u8, len, if PAGES.get() == Some(0) { GRANULE } else { PAGE }, &mut sent) } {
            Ok(went) => {
                if super::census::on() {
                    // SAFETY: the caller's.
                    unsafe { super::census::sent("again", kind, address, from, len, went) };
                }
                self.counts.bytes.fetch_add(went, Relaxed);
                self.counts.spared.fetch_add(len - went, Relaxed);
            }
            Err(why) => self.why(&why),
        }
    }

    /// Did anybody write behind the bytes a counted list is said to have, since it was unlocked the last time? (Then the count is not all.)
    ///
    /// # Safety
    /// `from` is readable for `len` bytes.
    unsafe fn look_behind(&self, from: usize, len: u64, bytes: u64) {
        // SAFETY: the caller's.
        let all = unsafe { std::slice::from_raw_parts(from as *const u8, len as usize) };
        let marks: Vec<u64> = all.chunks(256).map(|c| std::hash::BuildHasher::hash_one(&std::hash::BuildHasherDefault::<std::hash::DefaultHasher>::default(), c)).collect();
        let had = self.behind.lock().unwrap_or_else(|e| e.into_inner()).insert(from, marks.clone());
        let first = bytes.div_ceil(256) as usize;
        let Some(had) = had.filter(|h| h.len() == marks.len() && first < h.len()) else { return };
        let other = had[first..].iter().zip(&marks[first..]).filter(|(a, b)| a != b).count() as u64;
        self.counts.behind[0].fetch_add((marks.len() - first) as u64, Relaxed);
        self.counts.behind[1].fetch_add(other, Relaxed);
        if other != 0 {
            self.why(&format!("a counted list has something new behind its end, of {len} bytes"));
        }
    }

    fn again(&self) -> MutexGuard<'_, HashMap<u64, Arc<Mutex<Sent>>>> {
        self.again.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Whether a buffer both use lies in memory that was opened for the card when it was new. Opened later, by its address, a page of streamed memory
    /// would never go back to Windows, and what others write into it at that moment could be lost.
    fn may_be_shown(&self, s: &Seen) -> bool {
        /// How many are told of.
        const TOLD: u64 = 8;
        let yes = pieces::around(s.address as usize).is_some();
        if !yes && self.counts.streamed.fetch_add(1, Relaxed) < TOLD {
            tracing::info!("PC renderer: a buffer the processor and the card both use lies in streamed memory, and gets copies: {s:x?}");
        }
        yes
    }

    fn took(&self, began: Instant) {
        self.counts.microseconds.fetch_add(began.elapsed().as_micros() as u64, Relaxed);
        slow::spent(On::Buffers, began.elapsed());
    }

    /// The engine made a buffer, or made it again; its first bytes are in its memory.
    ///
    /// # Safety
    /// `object` is a buffer object of the engine's, alive for the call.
    pub(crate) unsafe fn created(&self, object: usize) {
        let began = Instant::now();
        // SAFETY: the caller's.
        let s = unsafe { self.seen(object) };
        self.let_go(object);
        self.counts.made.fetch_add(1, Relaxed);
        if self.space.in_arena(s.address) {
            self.space.in_place(s.address, s.len);
            self.counts.framed.fetch_add(1, Relaxed);
            return;
        }
        if s.texture() || s.len == 0 || !Space::holds(s.address, s.len) {
            self.counts.nowhere.fetch_add(1, Relaxed);
            if s.address != 0 && s.len != 0 && !s.texture() {
                self.why(&format!("a buffer past the space's end at {:#x}: {s:?}", s.address));
            }
            return;
        }
        self.space.fillers().made(object, s.address, s.len, s.bind & TO_WRITE_BY_CARD != 0);
        let over_the_bus = s.bind & TO_WRITE_BY_CARD != 0 || IN_PLACE.get() != Some(1);
        let shown = if s.coherent() && over_the_bus && self.may_be_shown(&s) {
            match self.space.show(s.address, s.len, Wants::Buffer) {
                Ok(true) => {
                    self.counts.shown.fetch_add(1, Relaxed);
                    self.in_place().insert(object, (s.address, s.len));
                    self.in_place_as.lock().unwrap_or_else(|e| e.into_inner()).insert(object, [s.bind, s.flags]);
                    true
                }
                Ok(false) => {
                    self.counts.beside.fetch_add(1, Relaxed);
                    false
                }
                Err(why) => {
                    self.why(&why);
                    false
                }
            }
        } else {
            false
        };
        if !shown {
            match self.space.hold(s.address, s.len) {
                Ok(moved) => {
                    self.books().insert(object, s.address, s.len);
                    if readable(s.address, s.len) {
                        // SAFETY: just looked.
                        unsafe { self.put("made", [s.bind, s.flags], s.address, s.address as usize, s.len) };
                        self.counts.at_making.fetch_add(s.len, Relaxed);
                    } else {
                        self.why("memory the processor cannot read");
                    }
                    if moved {
                        (self.moved)(s.address, s.len);
                    }
                }
                Err(why) => self.why(&why),
            }
        }
        if s.bind & CONSTANTS != 0 {
            // SAFETY: the caller's: such an object has its record's address there.
            let record = unsafe { get::<usize>(object + 0x38) };
            if record != 0 {
                (self.constants)(record);
            }
        }
        self.took(began);
    }

    /// The processor is through with writing, by the engine's record of its lock (before the engine's own function ends that).
    ///
    /// # Safety
    /// `lock` is a lock of the engine's (64 bytes), its object and the memory it hands out alive for the call.
    pub(crate) unsafe fn unlocked(&self, lock: usize) {
        const TO_READ: u8 = 1;
        // SAFETY: the caller's.
        let (from, object, mode) = unsafe { (get::<usize>(lock), get::<usize>(lock + 0x30), get::<u8>(lock + 0x3c)) };
        if from == 0 || object == 0 || mode == TO_READ {
            return;
        }
        let began = Instant::now();
        // SAFETY: the caller's.
        let s = unsafe { self.seen(object) };
        if self.space.in_arena(s.address) {
            self.space.in_place(s.address, s.len);
            return;
        }
        if s.texture() {
            // Rows of texels, which the card copies from where it has memory for them.
            // SAFETY: the caller's: the lock says how many bytes it handed out.
            let len = u64::from(unsafe { get::<u32>(lock + 0x18) });
            if len != 0 && self.space.backed(from as u64, len) {
                // (Three of them bring the same 150 KiB every frame.)
                match super::MARKS.get().filter(|_| len >= SMALL && KNOWN.get() != Some(0)) {
                    // SAFETY: the memory of the lock.
                    Some(&marks) => unsafe { self.put_new([s.bind, s.flags], marks, from as u64, from, len) },
                    // SAFETY: the same.
                    None => unsafe { self.put("texels", [s.bind, s.flags], from as u64, from, len) },
                }
            }
            return;
        }
        if s.len == 0 || !Space::holds(s.address, s.len) {
            return;
        }
        // SAFETY: the caller's: what was written, if the engine says it (from the first byte of the whole).
        let [begin, end] = unsafe { get::<[u64; 2]>(lock + 0x20) };
        let inside = s.flags & INSIDE != 0;
        let part = !inside && begin < end && end <= s.len;
        let (at, mut len) = if part { (begin, end - begin) } else { (0, s.len) };
        if let Some(bytes) = taken().filter(|&n| !part && n <= s.len && COUNTED.get() != Some(0)) {
            if checked() {
                // SAFETY: the memory of the lock, all of it.
                unsafe { self.look_behind(from, s.len, bytes) };
            }
            self.counts.counted[0].fetch_add(bytes, Relaxed);
            self.counts.counted[1].fetch_add(s.len - bytes, Relaxed);
            len = bytes;
            if len == 0 {
                self.counts.unlocks.fetch_add(1, Relaxed);
                self.took(began);
                return;
            }
        }
        self.counts.unlocks.fetch_add(1, Relaxed);
        self.counts.parts.fetch_add(u64::from(part), Relaxed);
        // (Inside another object's bytes the pointer says where.)
        let address = if inside { from as u64 } else { s.address };
        let marks = super::MARKS.get().filter(|_| len >= SMALL && s.bind & TO_WRITE_BY_CARD == 0 && KNOWN.get() != Some(0));
        match marks {
            // SAFETY: the memory of the lock, or the part of it that was written.
            Some(&marks) => unsafe { self.put_new([s.bind, s.flags], marks, address + at, from + at as usize, len) },
            None => {
                self.counts.as_they_are[usize::from(s.bind & TO_WRITE_BY_CARD != 0)].fetch_add(len, Relaxed);
                // SAFETY: as above.
                unsafe { self.put(if s.bind & TO_WRITE_BY_CARD != 0 { "card-writes" } else { "small" }, [s.bind, s.flags], address + at, from + at as usize, len) }
            }
        }
        self.took(began);
    }

    /// The processor wrote a buffer's bytes without a lock (the engine's copies of vertices for its editor).
    ///
    /// # Safety
    /// As [`Self::created`].
    pub(crate) unsafe fn filled(&self, object: usize) {
        let held = self.books().by_object.get(&object).copied();
        if let Some((address, len)) = held {
            self.counts.filled.fetch_add(1, Relaxed);
            // SAFETY: the memory of a live buffer of the engine's.
            unsafe { self.put("filled", [0; 2], address, address as usize, len) };
        }
    }

    /// The engine gives a buffer's memory up.
    pub(crate) fn released(&self, object: usize) {
        if self.let_go(object) {
            self.counts.gone.fetch_add(1, Relaxed);
        }
    }

    fn let_go(&self, object: usize) -> bool {
        self.space.fillers().gone(object);
        let both = self.in_place().remove(&object);
        if let Some((address, len)) = both {
            self.space.no_longer(address, len);
        }
        let held = self.books().remove(object);
        if let Some((address, len)) = held {
            self.again().remove(&address);
            self.space.let_go(address, len);
        }
        held.is_some()
    }

    /// Streamed memory goes back: the buffers that lie in it are gone, whatever becomes of their objects.
    pub(crate) fn streamed_out(&self, address: u64, len: u64) {
        self.space.fillers().all_gone(address, len);
        let gone: Vec<(u64, u64)> = {
            let mut b = self.books();
            let objects: Vec<usize> = b.by_address.range((address, 0)..(address + len.max(1), 0)).map(|((_, object), _)| *object).collect();
            objects.into_iter().filter_map(|o| b.remove(o)).collect()
        };
        let both: Vec<_> = self.in_place().extract_if(|_, (a, _)| a.wrapping_sub(address) < len.max(1)).map(|(_, bytes)| bytes).collect();
        both.into_iter().for_each(|(address, len)| self.space.no_longer(address, len));
        self.counts.streamed_out.fetch_add(gone.len() as u64, Relaxed);
        for (address, len) in gone {
            self.again().remove(&address);
            self.space.let_go(address, len);
        }
    }

    /// Every buffer there is, by address: its bytes, bind and memory flags, whether the card reads the title's own memory there, and for those
    /// that are meant to be read there what the system says of that memory.
    ///
    /// # Safety
    /// The engine makes and releases no buffer meanwhile (else a line is wrong).
    pub(crate) unsafe fn all(&self) -> String {
        let meant = self.in_place().clone();
        let mut all: Vec<(u64, u64, usize, bool)> = self.books().by_object.iter().map(|(&o, &(a, len))| (a, len, o, false)).collect();
        all.extend(meant.into_iter().map(|(o, (a, len))| (a, len, o, true)));
        all.sort_unstable();
        let mut text = String::new();
        for (address, len, object, meant) in all {
            // SAFETY: the caller's: an object that is alive.
            let s = unsafe { Seen::at(object) };
            let there = self.space.pointer(address) == Some(address as *mut u8);
            text += &format!("{address:#x} +{len:#x} object {object:#x} bind {:#x} flags {:#x} {}", s.bind, s.flags, if there { "title" } else { "card" });
            if meant {
                let mut m = MEMORY_BASIC_INFORMATION::default();
                // SAFETY: a plain query into our own structure.
                unsafe { VirtualQuery(Some(address as *const _), &mut m, size_of_val(&m)) };
                text += &format!(
                    " MEANT allocation {:#x} region {:#x} +{:#x} protect {:#x} type {:#x}",
                    m.AllocationBase as usize, m.BaseAddress as usize, m.RegionSize, m.Protect.0, m.Type.0
                );
            }
            text.push('\n');
        }
        text
    }

    pub(crate) fn line(&self) -> String {
        let c = &self.counts;
        let n = |v: &AtomicU64| v.load(Relaxed);
        let held = self.books().by_object.len();
        format!(
            "buffers: {} made ({} shown in place, {} beside memory of the card's, {} in the frames' data, {} without memory), {} gone, {} streamed out, {held} held; {} unlocks ({} of a part), \
             {} filled; {} MiB copied, {} MiB not (the card had them; looked at again: {} pieces of 256 bytes, {} others), {:.1} ms; {:?}",
            n(&c.made),
            n(&c.shown),
            n(&c.beside),
            n(&c.framed),
            n(&c.nowhere),
            n(&c.gone),
            n(&c.streamed_out),
            n(&c.unlocks),
            n(&c.parts),
            n(&c.filled),
            n(&c.bytes) >> 20,
            n(&c.spared) >> 20,
            n(&c.looked),
            n(&c.other),
            n(&c.microseconds) as f64 / 1000.0,
            self.whys.lock().unwrap_or_else(|e| e.into_inner()),
        ) + &{
            let [first, lies, card, others, new, ends] = self.space.counts.went.each_ref().map(|v| n(v) >> 20);
            format!(
                "; copied, MiB: {} at the making, {} small, {} of buffers the card writes; at unlocks: {first} seen first, {lies} lie otherwise, {card} where the card wrote, {others} where somebody else wrote, \
                 {new} new, {ends} ends",
                n(&c.at_making) >> 20,
                n(&c.as_they_are[0]) >> 20,
                n(&c.as_they_are[1]) >> 20,
            )
        } + &{
            let [went, not] = c.counted.each_ref().map(|v| n(v) >> 10);
            format!("; counted lists: {went} KiB went, {not} KiB nobody had written did not; behind their ends {} pieces looked at, {} new", n(&c.behind[0]), n(&c.behind[1]))
        } + &self.in_place_line()
    }

    /// Those that lie in the computer's memory for both processors now, by how the engine binds them: the card reads them over the bus.
    fn in_place_line(&self) -> String {
        let there = self.in_place().clone();
        let mut kinds: HashMap<[u16; 2], [u64; 2]> = HashMap::new();
        {
            let mut all = self.in_place_as.lock().unwrap_or_else(|e| e.into_inner());
            all.retain(|object, _| there.contains_key(object));
            for (object, kind) in all.iter() {
                let of = kinds.entry(*kind).or_default();
                of[0] += 1;
                of[1] += there[object].1;
            }
        }
        let mut kinds: Vec<_> = kinds.into_iter().collect();
        kinds.sort_by_key(|(kind, [_, bytes])| (std::cmp::Reverse(*bytes), *kind));
        let some = kinds.iter().take(10).map(|([bind, flags], [n, bytes])| format!("{n} of bind {bind:#x} flags {flags:#x} with {} KiB", bytes >> 10)).collect::<Vec<_>>();
        format!("; read over the bus: {} now ({})", there.len(), some.join(", "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::testgpu::Gpu;
    use windows::Win32::System::Memory::{MEM_COMMIT, MEM_DECOMMIT, MEM_RESERVE, PAGE_READWRITE, VirtualAlloc, VirtualFree};

    /// Memory at an address of the title's, for good.
    fn memory(at: usize, bytes: usize) -> usize {
        // SAFETY: a plain reservation of our own.
        let p = unsafe { VirtualAlloc(Some(at as *const _), bytes, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE) } as usize;
        assert_eq!(p, at, "the place is free");
        p
    }

    fn put<T>(at: usize, value: T) {
        // SAFETY: memory of the test's.
        unsafe { (at as *mut T).write_unaligned(value) }
    }

    /// An engine's buffer: its bytes' address, count, stride, bind and memory flags.
    fn object(address: usize, count: u32, stride: u16, bind: u16, flags: u16) -> Box<[u64; 9]> {
        let o = Box::new([0u64; 9]);
        let at = o.as_ptr() as usize;
        put(at + 8, count);
        put(at + 0xc, stride);
        put(at + 0xe, bind);
        put(at + 0x10, flags);
        put(at + 0x18, address);
        o
    }

    fn lock(pointer: usize, object: usize, part: [u64; 2], mode: u8) -> Box<[u64; 8]> {
        let l = Box::new([0u64; 8]);
        let at = l.as_ptr() as usize;
        put(at, pointer);
        put(at + 0x20, part);
        put(at + 0x30, object);
        put(at + 0x3c, mode);
        l
    }

    #[test]
    fn it_is_known_what_the_processor_alone_fills() {
        let mut f = Fillers::default();
        f.made(1, 1000, 500, false);
        f.made(2, 1200, 100, false);
        f.made(3, 1500, 500, true);
        assert!(f.processor_alone(1000, 500) && f.processor_alone(1250, 200) && f.processor_alone(1499, 0));
        assert!(!f.processor_alone(1400, 101) && !f.processor_alone(1600, 4) && !f.processor_alone(999, 4) && !f.processor_alone(5000, 4));
        // The card writes in the middle of it.
        f.made(4, 1100, 10, true);
        assert!(!f.processor_alone(1000, 101) && f.processor_alone(1000, 100) && f.processor_alone(1110, 50));
        // The same object is another buffer now; memory that went back takes what lay there along.
        f.made(4, 9000, 10, false);
        assert!(f.processor_alone(1000, 500) && f.processor_alone(9000, 10));
        f.all_gone(1000, 300);
        assert!(!f.processor_alone(1000, 4) && f.processor_alone(9000, 10));
        f.gone(4);
        assert!(!f.processor_alone(9000, 10) && f.by_object.len() == 1);
    }

    #[test]
    fn bytes_with_a_page_missing_are_not_read() {
        const AT: usize = 0x9_4e00_0000;
        const BYTES: usize = 4 * GRANULE as usize;
        // Memory behind the first, the second and the fourth page.
        // SAFETY: plain reservations of our own.
        unsafe {
            assert_eq!(VirtualAlloc(Some(AT as *const _), BYTES, MEM_RESERVE, PAGE_READWRITE) as usize, AT, "the place is free");
            for page in [0, 1, 3] {
                assert!(!VirtualAlloc(Some((AT + page * GRANULE as usize) as *const _), GRANULE as usize, MEM_COMMIT, PAGE_READWRITE).is_null());
            }
        }
        let (at, page) = (AT as u64, GRANULE);
        for (from, len, there) in [
            (0, 1, true),
            (0, 2 * page, true),
            (page - 1, 2, true),
            (8, 2 * page - 8, true),
            (8, 2 * page - 7, false),
            (2 * page - 1, 1, true),
            (2 * page - 1, 2, false),
            (2 * page, 16, false),
            (page, 3 * page, false),
            (3 * page, page, true),
            (3 * page + 5, page, false),
        ] {
            assert_eq!(readable(at + from, len), there, "{from:#x} +{len:#x}");
        }
        assert!(!readable(0x10, 16));
    }

    #[test]
    fn the_card_has_what_the_processor_wrote_as_long_as_the_buffer_lives() {
        let _card_test = crate::d3d::tests::one_at_a_time();
        let Some(gpu) = Gpu::get() else { return };
        const AT: usize = 0x9_4000_0000;
        let m = memory(AT, 1 << 20);
        let space = Arc::new(Space::new(&gpu.device).expect("the space"));
        let (told, went) = (Arc::new(Mutex::new(Vec::new())), Arc::new(Mutex::new(Vec::new())));
        let buffers = Buffers::new(space.clone(), {
            let told = told.clone();
            Box::new(move |record| told.lock().unwrap().push(record))
        }, {
            let went = went.clone();
            Box::new(move |address, len| went.lock().unwrap().push((address, len)))
        });
        // SAFETY: the card's memory behind an address the test has backed.
        let on_card = |at: usize| unsafe { space.pointer(at as u64).expect("memory of the card's").cast::<u32>().read_unaligned() };
        let at = |o: &Box<[u64; 9]>| o.as_ptr() as usize;

        // Made with bytes in it, 20 of them rounded up to 32 (vertices).
        put(m + 0x100, [1u32, 2, 3, 4, 5]);
        let a = object(m + 0x100, 5, 4, 1, 0);
        // SAFETY: objects and locks of the test's, here and below.
        unsafe { buffers.created(at(&a)) };
        assert_eq!([0, 4, 16].map(|i| on_card(m + 0x100 + i)), [1, 2, 5]);
        assert_eq!(buffers.books().by_object[&at(&a)], ((m + 0x100) as u64, 32));
        // Written again, but the lock says only which part; then all of it; a lock to read changes nothing.
        put(m + 0x100, [10u32, 20, 30, 40, 50]);
        unsafe { buffers.unlocked(lock(m + 0x100, at(&a), [4, 12], 2).as_ptr() as usize) };
        assert_eq!([0, 4, 8, 12].map(|i| on_card(m + 0x100 + i)), [1, 20, 30, 4]);
        put(m + 0x100, [11u32, 21]);
        unsafe { buffers.unlocked(lock(m + 0x100, at(&a), [0, 0], 1).as_ptr() as usize) };
        assert_eq!(on_card(m + 0x100), 1);
        unsafe { buffers.unlocked(lock(m + 0x100, at(&a), [0, 0], 2).as_ptr() as usize) };
        assert_eq!([0, 4, 8].map(|i| on_card(m + 0x100 + i)), [11, 21, 30]);
        // Of a list the engine has counted what it counted goes, once; the next lock is of all again.
        put(m + 0x100, [12u32, 22, 32]);
        written(Some(8));
        unsafe { buffers.unlocked(lock(m + 0x100, at(&a), [0, 0], 2).as_ptr() as usize) };
        assert_eq!([0, 4, 8].map(|i| on_card(m + 0x100 + i)), [12, 22, 30]);
        put(m + 0x100, [13u32, 23]);
        written(Some(0));
        unsafe { buffers.unlocked(lock(m + 0x100, at(&a), [0, 0], 2).as_ptr() as usize) };
        assert_eq!([0, 4, 8].map(|i| on_card(m + 0x100 + i)), [12, 22, 30]);
        // (More than there is room for is no count.)
        for n in [Some(4096), None] {
            put(m + 0x100, [n.map_or(11, |_| 14u32), n.map_or(21, |_| 24), n.map_or(30, |_| 34)]);
            written(n);
            unsafe { buffers.unlocked(lock(m + 0x100, at(&a), [0, 0], 2).as_ptr() as usize) };
            assert_eq!([0, 4, 8].map(|i| on_card(m + 0x100 + i)), if n.is_some() { [14, 24, 34] } else { [11, 21, 30] });
        }
        // Without a lock.
        put(m + 0x100, 12u32);
        unsafe { buffers.filled(at(&a)) };
        assert_eq!(on_card(m + 0x100), 12);

        // Memory both write is shown in place, if it was opened when it was new: nothing is copied, nothing is held.
        pieces::open_with(&gpu.device).expect("a device that opens memory");
        let new = pieces::new(1 << 20, 0).expect("a piece") + 0x2_0000;
        let b = object(new, 64, 4, 0, 2);
        unsafe { buffers.created(at(&b)) };
        put(new, 77u32);
        assert_eq!((on_card(new), space.pointer(new as u64).unwrap() as usize), (77, new));
        // Streamed memory was not: a copy when it is made and whenever the engine has filled it, and Windows gets the page back.
        let dents = object(m + 0x8_0000, 16, 4, 1, 2);
        put(m + 0x8_0000, 70u32);
        unsafe { buffers.created(at(&dents)) };
        put(m + 0x8_0000, 71u32);
        assert_eq!((space.is_shown((m + 0x8_0000) as u64), on_card(m + 0x8_0000)), (false, 70));
        unsafe { buffers.filled(at(&dents)) };
        assert_eq!((on_card(m + 0x8_0000), space.opened_by_address()), (71, 0));
        buffers.released(at(&dents));
        // SAFETY: memory of the test's that nobody has any more.
        unsafe { VirtualFree((m + 0x8_0000) as *mut _, 0x1_0000, MEM_DECOMMIT) }.expect("the page goes back");
        // Shown because a view of it came first: the buffer has the card's memory all the same, and who has views of it is told.
        let early = (m + 0x5_0000) as u64;
        assert_eq!(space.show(early, 64, Wants::Perhaps), Ok(true));
        let f = object(m + 0x5_0000, 16, 4, 0, 0);
        put(m + 0x5_0000, 8u32);
        unsafe { buffers.created(at(&f)) };
        assert_eq!((space.is_shown(early), on_card(m + 0x5_0000), std::mem::take(&mut *went.lock().unwrap())), (false, 8, vec![(early, 64)]));
        put(m + 0x5_0000, 9u32);
        assert_eq!(on_card(m + 0x5_0000), 8);
        buffers.released(at(&f));
        // The one both use goes, and nobody needs the title's memory there any more; made again it does.
        assert!(!space.may_go(new as u64));
        buffers.released(at(&b));
        assert!(space.may_go(new as u64));
        unsafe { buffers.created(at(&b)) };
        unsafe { buffers.created(at(&b)) };
        buffers.released(at(&b));
        assert!(space.may_go(new as u64) && went.lock().unwrap().is_empty());
        // Beside memory of the card's it gets a copy like the others.
        put(m + 0x200, 5u32);
        let c = object(m + 0x200, 4, 4, 0, 3);
        unsafe { buffers.created(at(&c)) };
        put(m + 0x200, 6u32);
        assert_eq!(on_card(m + 0x200), 5);
        unsafe { buffers.unlocked(lock(m + 0x200, at(&c), [0, 0], 2).as_ptr() as usize) };
        assert_eq!(on_card(m + 0x200), 6);

        // Constants: the record is passed on.
        let d = object(m + 0x3000, 4, 16, CONSTANTS, 0);
        put(at(&d) + 0x38, 0x1234usize);
        unsafe { buffers.created(at(&d)) };
        assert_eq!(*told.lock().unwrap(), [0x1234]);

        // Gone: by the engine's word, by streaming, and because the object was made again.
        let far = memory(AT + (32 << 20), 1 << 20);
        buffers.released(at(&a));
        buffers.released(at(&a));
        put(at(&d) + 0x18, far);
        unsafe { buffers.created(at(&d)) };
        assert_eq!(buffers.books().by_address.keys().copied().collect::<Vec<_>>(), [((m + 0x200) as u64, at(&c)), (far as u64, at(&d))]);
        assert!(space.backed(far as u64, 64));
        buffers.streamed_out(far as u64, 0x1000);
        assert_eq!(buffers.books().by_object.len(), 1);
        buffers.released(at(&d));
        // (The memory goes some frames later, and only what nobody holds.)
        (0..10).for_each(|_| space.frame());
        assert!(space.backed((m + 0x200) as u64, 16) && !space.backed(far as u64, 16));
        // An object whose memory cannot be read has some on the card all the same.
        let e = object(AT + (64 << 20), 4, 4, 0, 0);
        unsafe { buffers.created(at(&e)) };
        assert_eq!(buffers.whys.lock().unwrap().keys().cloned().collect::<Vec<_>>(), ["memory the processor cannot read"]);
        assert!(gpu.complaints().is_empty());
    }
}
