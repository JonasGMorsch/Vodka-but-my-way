//! Memory the engine writes for the card and reads itself: the processor's own, with a copy on the card.
//!
//! On the console three of the frame heaps and a few pools (what is placed in the world, draws, transforms) are memory the processor keeps
//! in its caches, and the card does not look into those. So the engine says of every stretch when it is done with it, and has the caches
//! written back: of the frame heaps once a frame, in a job whose end the card waits for, and piece by piece of what is added later. (One
//! function does it, called from 33 places.)
//!
//! On a PC such memory is ordinary memory, which the card reads over the bus, and it reads much of it in small pieces: 1.5 ms of a frame at
//! 2560x1440. In the card's memory it cannot be: the processor reads that 65 times slower, and the game went at 12 frames a second. So there
//! are both, and a stretch goes to the card when the engine says that it is done. The rule is the engine's own; nothing is watched, compared
//! or guessed.
//!
//! The engine forgets one thing, which nobody sees on the console because the caches are small there and what is in them reaches the memory
//! soon enough: the record of a draw that no batch takes ([`super::hooks`], `draw_described`). We say that for it.
//! `LARP_PC_RENDER_CACHED_CHECK=1` looks for more of that kind, in the frame heaps at each of their turns and in all of it now and then.
//!
//! Exactly the bytes that were named are copied, though the console writes back whole lines of a cache: two threads that are done with
//! neighbours in one line would else put the other's old bytes over its new ones.
//!
//! What the job copies is large, and threads go on with the lasting data in it. A cache has the newest bytes whoever writes them back; of two
//! copies the last one stays, and that may have begun first. So the job looks after each [`BLOCK`] whether somebody was done with a piece of
//! it meanwhile, and copies that block again.
//!
//! Most of what the job copies the card has already: a heap holds nearly the bytes it held when it was its turn before, and the lasting data
//! hardly changes. V7 measured 17 MB a frame and 4 of them new. So the job keeps a mark of 64 bits for each [`MARKED`] bytes it sent, and sends
//! only those whose mark is another now (`LARP_HEAP_UNCHANGED=0`: all). Whoever else sends bytes has their marks forgotten, before and after.
//! Where the card itself may write ([`Cached::card_writes`]), nothing is ever taken for known.
//!
//! But for one view: the engine makes a writable one of the whole block, for seven programs that put the parts of things that are to be drawn into a
//! list of the card's own. Taken at its word it made nothing known at all, ever (found on 12/27): 17 MB a frame were marked for nothing and sent, one
//! thread was at it for 4.3 ms, and the card waited for that before it began a frame. It is not taken at its word: `LARP_PC_KNOWN_FRAMES=0` (live) does,
//! and `LARP_PC_KNOWN_CHECK=1` looks into the card's copy for bytes that are not those last sent there.
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hasher};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering::Acquire, Ordering::Relaxed, Ordering::Release, Ordering::SeqCst, fence};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use std::time::Instant;

use super::mapper::Mapper;
use super::live::Live;
/// A line of a cache, and what the card's memory is best written in.
const LINE: usize = 64;
/// What the check looks at in one piece.
const PAGE: usize = 4096;
/// A large stretch is copied in blocks of this many bytes, each until nobody was at work in it.
const BLOCK: usize = 64 << 10;
/// From this many bytes on the time of a copy is taken.
const LARGE: usize = 64 << 10;
/// What has one mark (as `larp_gpu::safecopy::marks_known` makes them).
pub(crate) const MARKED: usize = 256;
/// Makes the marks of so many times [`MARKED`] bytes from an address on, none of them 0. `false`: it could not read them.
pub(crate) type Marks = fn(*const u8, &mut [u64]) -> bool;
/// Threads count their stretches in so many places, each on lines of its own.
const LANES: usize = 32;

#[repr(align(128))]
struct Alone<T>(T);

/// The calling thread's own of [`LANES`] (or nearly).
fn lane() -> usize {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    thread_local!(static MINE: usize = NEXT.fetch_add(1, Relaxed) as usize % LANES);
    MINE.with(|m| *m)
}

/// What the card has, by marks.
struct Known {
    marks: Marks,
    /// Of each [`MARKED`] bytes the mark of what was sent; 0: not known.
    sent: Box<[AtomicU64]>,
    /// The card may write there.
    wary: Box<[AtomicBool]>,
    /// There is a view of all of it the card may write to.
    all: AtomicBool,
    /// Of each block: a job is at it. (Two of them may be under way. The one that read first must not send last.)
    held: Box<[AtomicBool]>,
    /// How far [`Cached::overwritten`] has come, and what it found the last time: where, and what should have been there.
    looked: AtomicUsize,
    odd: Mutex<Vec<(usize, u64)>>,
}

/// `LARP_PC_KNOWN_FRAMES=0`: with a writable view of the whole block nothing in it is known.
static KNOWN_FRAMES: Live = Live::new("LARP_PC_KNOWN_FRAMES");

/// Bytes of a block on their way.
const TAKE: usize = 8 << 10;
#[repr(align(64))]
struct Taken([u8; TAKE + LINE]);
thread_local!(static TAKEN: std::cell::RefCell<Box<Taken>> = std::cell::RefCell::new(Box::new(Taken([0; TAKE + LINE]))));

/// A block that nobody else's job is at.
struct Held<'a>(&'a AtomicBool);

impl Held<'_> {
    fn new(of: &AtomicBool) -> Held<'_> {
        while of.compare_exchange_weak(false, true, Acquire, Relaxed).is_err() {
            std::hint::spin_loop();
        }
        Held(of)
    }
}

impl Drop for Held<'_> {
    fn drop(&mut self) {
        self.0.store(false, Release);
    }
}

/// One stretch in [`Cached::sent`]; the bytes lie below.
const ONE: u64 = 1 << 40;

pub(crate) struct Cached {
    /// Where the processor has it, and where it finds the card's copy.
    own: usize,
    card: usize,
    len: usize,
    /// The processor does not see the card's copy: what the engine is done with goes there with the next lists ([`super::twins`]).
    twins: Option<Arc<Mapper>>,
    /// Since the last line: how many stretches ([`ONE`] each) and bytes, in one word, for threads say so thousands of times a frame; and the
    /// bytes and the nanoseconds of the large ones.
    sent: Box<[Alone<AtomicU64>]>,
    large: AtomicU64,
    ns: AtomicU64,
    /// Of the large ones, the bytes the card did not have; and of these, those that go every time because the card may write there.
    new: AtomicU64,
    wary: AtomicU64,
    known: Option<Known>,
    /// Jobs that are copying a large stretch now.
    copying: Alone<AtomicU32>,
    /// Of each block how often somebody was done with a piece of it while a job was copying; and how many blocks were copied again since the last line.
    pieces: Box<[AtomicU32]>,
    again: AtomicU64,
    /// With `LARP_PC_RENDER_CACHED_CHECK=1`.
    watch: Option<Watch>,
}

/// What the engine said, to find what it did not.
struct Watch {
    /// What the card must have.
    shadow: Mutex<Vec<u8>>,
    /// Who said something: the place in the engine's code, how often, and of how many bytes.
    who: Mutex<HashMap<usize, (u64, u64)>>,
    /// Pages with bytes it had not said when last looked at, each with a mark of what was in it.
    open: Mutex<Vec<(usize, u64)>>,
}

impl Watch {
    fn new(len: usize) -> Watch {
        Watch { shadow: Mutex::new(vec![0; len]), who: Mutex::default(), open: Mutex::default() }
    }

    fn shadow(&self) -> MutexGuard<'_, Vec<u8>> {
        self.shadow.lock().unwrap_or_else(|e| e.into_inner())
    }
}

/// Bytes that are others now than the engine last said: where a stretch of them begins, its length, and how many of it they are.
pub(crate) type Unsaid = (usize, usize, usize);

/// Whether what the engine never said is looked for.
fn checked() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("LARP_PC_RENDER_CACHED_CHECK").is_ok_and(|v| v.trim() == "1"))
}

impl Cached {
    /// # Safety
    /// Both are `len` bytes of nought, mapped for as long as this lives, and lie alike within a [`LINE`].
    pub(crate) unsafe fn new(own: usize, card: usize, len: usize) -> Cached {
        debug_assert_eq!(own % LINE, card % LINE);
        let none = || AtomicU64::new(0);
        let pieces = (0..len.div_ceil(BLOCK)).map(|_| AtomicU32::new(0)).collect();
        let sent = std::iter::repeat_with(|| Alone(none())).take(LANES).collect();
        let marks = super::MARKS.get().filter(|_| !std::env::var("LARP_HEAP_UNCHANGED").is_ok_and(|v| v.trim() == "0")).copied();
        let (large, ns, new, wary, again) = (none(), none(), none(), none(), none());
        let copying = Alone(AtomicU32::new(0));
        let mut c = Cached { own, card, len, sent, large, ns, new, wary, known: None, copying, twins: None, pieces, again, watch: checked().then(|| Watch::new(len)) };
        c.marked_by(marks);
        c
    }

    fn marked_by(&mut self, marks: Option<Marks>) {
        let n = self.len.div_ceil(MARKED);
        self.known = marks.map(|marks| Known {
            marks,
            sent: std::iter::repeat_with(|| AtomicU64::new(0)).take(n).collect(),
            wary: std::iter::repeat_with(|| AtomicBool::new(false)).take(n).collect(),
            all: AtomicBool::new(false),
            held: std::iter::repeat_with(|| AtomicBool::new(false)).take(self.len.div_ceil(BLOCK)).collect(),
            looked: AtomicUsize::new(0),
            odd: Mutex::default(),
        });
    }

    /// The card may write to a stretch, from now on: what it holds is never taken for known there. (Some of it for good, for a view that says so
    /// is used again without a word.)
    pub(crate) fn card_writes(&self, at: usize, bytes: usize) {
        let (Some(k), Some((off, n))) = (&self.known, self.inside(at, bytes)) else { return };
        if (off, n) == (0, self.len) {
            return k.all.store(true, SeqCst);
        }
        k.wary[off / MARKED..=(off + n - 1) / MARKED].iter().filter(|w| !w.load(Relaxed)).for_each(|w| w.store(true, SeqCst));
    }

    /// What was sent there is not known any more.
    fn forget(&self, off: usize, n: usize) {
        if let Some(k) = &self.known {
            k.sent[off / MARKED..=(off + n - 1) / MARKED].iter().filter(|m| m.load(Relaxed) != 0).for_each(|m| m.store(0, Release));
        }
    }

    /// Somebody else sends these bytes, or did. A job that copies the blocks now does them again; one that begins later sees the newest bytes, for
    /// it counts itself before it reads any.
    fn told(&self, off: usize, n: usize) {
        fence(SeqCst);
        if self.copying.0.load(SeqCst) != 0 {
            self.pieces[off / BLOCK..=(off + n - 1) / BLOCK].iter().for_each(|p| _ = p.fetch_add(1, SeqCst));
        }
        self.forget(off, n);
    }

    /// The same where only the card sees its copy, which `mapper` knows as the twin of these bytes.
    ///
    /// # Safety
    /// `own` is mapped for as long as this lives.
    pub(crate) unsafe fn of_twins(own: usize, len: usize, mapper: Arc<Mapper>) -> Cached {
        // SAFETY: the caller's; the other place is never used.
        Cached { twins: Some(mapper), ..unsafe { Cached::new(own, own, len) } }
    }

    /// The engine is done with a stretch of memory: the card is to see it. `false`: nothing of it is in here.
    ///
    /// # Safety
    /// As the engine promises: the stretch is memory of its own, and nobody writes to it now.
    pub(crate) unsafe fn written_back(&self, at: usize, bytes: usize) -> bool {
        let Some((off, n)) = self.inside(at, bytes) else { return false };
        let began = (n >= LARGE).then(Instant::now);
        // (First: who is copying the block sees it, or is over before this begins. And after: he may have been faster, with newer bytes.)
        self.told(off, n);
        // SAFETY: inside; the rest is the caller's.
        unsafe { self.copy(off, n) };
        self.told(off, n);
        self.said(n, began);
        true
    }

    /// The same for a large stretch in which threads may be at work: whatever they are done with, here too, the card has their newest bytes in
    /// the end.
    ///
    /// # Safety
    /// The stretch is memory of the engine's. What is written to it meanwhile is said to be done, or comes with the next call.
    pub(crate) unsafe fn written_back_whole(&self, at: usize, bytes: usize) {
        // SAFETY: inside; the rest is the caller's.
        self.whole(at, bytes, |from, off, n| unsafe { self.copy_of(from, off, n) });
    }

    /// A stretch in pieces of about `size` bytes for several threads, none of which has a block of another's.
    pub(crate) fn pieces_of(&self, at: usize, bytes: usize, size: usize) -> Vec<(usize, usize)> {
        let Some((off, n)) = self.inside(at, bytes) else { return Vec::new() };
        let (size, mut from, mut all) = (size.next_multiple_of(BLOCK), off, Vec::new());
        while from < off + n {
            let to = ((from / size + 1) * size).min(off + n);
            all.push((self.own + from, to - from));
            from = to;
        }
        all
    }

    /// `copy` copies some bytes from an address to a place in here.
    fn whole(&self, at: usize, bytes: usize, copy: impl Fn(*const u8, usize, usize)) {
        let Some((off, n)) = self.inside(at, bytes) else { return };
        let began = Instant::now();
        struct Over<'a>(&'a AtomicU32);
        impl Drop for Over<'_> {
            fn drop(&mut self) {
                self.0.fetch_sub(1, SeqCst);
            }
        }
        self.copying.0.fetch_add(1, SeqCst);
        let _over = Over(&self.copying.0);
        fence(SeqCst);
        let mut from = off;
        while from < off + n {
            let (block, to) = (&self.pieces[from / BLOCK], ((from / BLOCK + 1) * BLOCK).min(off + n));
            let held = self.known.as_ref().map(|k| Held::new(&k.held[from / BLOCK]));
            // (An end, should somebody never stop: then he is the last one to copy.)
            for _ in 0..1000 {
                let before = block.load(Acquire);
                self.changed(from, to, &copy);
                // What was copied is there before it is looked: a load does not wait for the stores in front of it.
                // SAFETY: every x86-64 processor has it.
                unsafe { std::arch::x86_64::_mm_mfence() };
                if block.load(Acquire) == before {
                    break;
                }
                self.forget(from, to - from);
                self.again.fetch_add(1, Relaxed);
            }
            drop(held);
            from = to;
        }
        self.said(n, Some(began));
    }

    /// Copies what the card does not have of a stretch within one block.
    ///
    /// What is new is taken once, and the mark is made of what was taken: threads go on writing there, and a mark of bytes that were others by the time
    /// they were sent would say of the card that it has what it never got. (17 pieces in 4,500 frames, before.)
    fn changed(&self, from: usize, to: usize, copy: &impl Fn(*const u8, usize, usize)) {
        let own = |off: usize| (self.own + off) as *const u8;
        let as_it_is = |from: usize, to: usize| {
            self.new.fetch_add((to - from) as u64, Relaxed);
            copy(own(from), from, to - from);
        };
        let (first, last) = (from.next_multiple_of(MARKED), to / MARKED * MARKED);
        let mut now = [0u64; BLOCK / MARKED];
        let known = self.known.as_ref().filter(|_| first < last);
        let Some(k) = known.filter(|k| (k.marks)(own(first), &mut now[..(last - first) / MARKED])) else {
            self.forget(from, to - from);
            return as_it_is(from, to);
        };
        // The ends that are no whole pieces go every time, and are never known.
        for (from, to) in [(from, first), (last, to)] {
            if from < to {
                self.forget(from, to - from);
                as_it_is(from, to);
            }
        }
        let all = k.all.load(Relaxed) && KNOWN_FRAMES.get() == Some(0);
        let is_new = |at: usize, mark: u64| all || k.wary[at / MARKED].load(Relaxed) || k.sent[at / MARKED].load(Relaxed) != mark;
        let send_piece = |from: usize, to: usize| TAKEN.with_borrow_mut(|taken| {
            self.new.fetch_add((to - from) as u64, Relaxed);
            // (It lies in a line as the engine's does.)
            let taken = &mut taken.0[self.own % LINE..][..to - from];
            // SAFETY: inside, and memory of ours. Others may write to it meanwhile: any of the bytes that are or were there will do, for whoever writes
            // says so afterwards, or the next job finds them.
            unsafe { std::ptr::copy_nonoverlapping(own(from), taken.as_mut_ptr(), to - from) };
            let mut marks = [0u64; TAKE / MARKED];
            let marks = &mut marks[..(to - from) / MARKED];
            let sure = (k.marks)(taken.as_ptr(), marks);
            for (at, mark) in (from..to).step_by(MARKED).zip(marks) {
                let known = sure && !all && !k.wary[at / MARKED].load(Relaxed);
                k.sent[at / MARKED].store(if known { *mark } else { 0 }, Release);
            }
            copy(taken.as_ptr(), from, to - from);
        });
        let is_wary = |at: usize| k.wary[at / MARKED].load(Relaxed) && k.sent[at / MARKED].load(Relaxed) == 0;
        // (In pieces the nearest cache holds: with a whole block at a time it took 3.7 ms a frame instead of 2.7.)
        let send = |from: usize, to: usize| (from..to).step_by(TAKE).for_each(|from| send_piece(from, (from + TAKE).min(to)));
        // What is new, as far as it goes on.
        let mut run = None;
        for (at, mark) in (first..last).step_by(MARKED).zip(now) {
            if is_new(at, mark) {
                self.wary.fetch_add(if is_wary(at) { MARKED as u64 } else { 0 }, Relaxed);
                run.get_or_insert(at);
            } else if let Some(from) = run.take() {
                send(from, at);
            }
        }
        if let Some(from) = run {
            send(from, last);
        }
    }

    /// Stretches (from the beginning of this, bytes) of the card's copy that are not what was last sent there: the card wrote to them. Looks at the next
    /// `bytes` of those that are known, and at all of them in time. What it finds it says the next time, if it is so still: a mark is written down a moment
    /// before the bytes go, and a job may be at it just then. For tests: the processor reads that memory slowly.
    pub(crate) fn overwritten(&self, bytes: usize) -> Vec<(usize, usize)> {
        let Some(k) = &self.known else { return Vec::new() };
        let (mut at, mut left, mut all) = (k.looked.load(Relaxed), bytes / MARKED, Vec::<(usize, usize)>::new());
        let is = |i: usize, sent: u64| {
            let mut now = [0];
            !(k.marks)((self.card + i * MARKED) as *const u8, &mut now) || now[0] == sent
        };
        let mut odd = k.odd.lock().unwrap_or_else(|e| e.into_inner());
        for (i, sent) in std::mem::take(&mut *odd) {
            if k.sent[i].load(Acquire) == sent && !is(i, sent) && k.sent[i].load(Acquire) == sent {
                match all.last_mut() {
                    Some((from, n)) if *from + *n == i * MARKED => *n += MARKED,
                    _ => all.push((i * MARKED, MARKED)),
                }
            }
        }
        for _ in 0..k.sent.len() {
            if left == 0 {
                break;
            }
            let i = at % k.sent.len();
            at = i + 1;
            let sent = k.sent[i].load(Acquire);
            if sent == 0 || (i + 1) * MARKED > self.len {
                continue;
            }
            left -= 1;
            if !is(i, sent) {
                odd.push((i, sent));
            }
        }
        k.looked.store(at, Relaxed);
        all
    }

    /// The part of a stretch that is in here: where it begins, and its bytes.
    fn inside(&self, at: usize, bytes: usize) -> Option<(usize, usize)> {
        let (from, to) = (at.max(self.own), at.saturating_add(bytes).min(self.own + self.len));
        (from < to).then(|| (from - self.own, to - from))
    }

    /// # Safety
    /// `n` bytes at `off` are in here.
    unsafe fn copy(&self, off: usize, n: usize) {
        // SAFETY: the caller's.
        unsafe { self.copy_of((self.own + off) as *const u8, off, n) };
    }

    /// # Safety
    /// As [`Self::copy`]; `from` are `n` bytes that lie in a line as those at `off` do.
    unsafe fn copy_of(&self, from: *const u8, off: usize, n: usize) {
        match self.twins.as_ref().and_then(|m| m.twins.as_ref()) {
            Some(twins) => twins.written(self.own + off, n),
            // SAFETY: the caller's.
            None => unsafe { send(from, (self.card + off) as *mut u8, n) },
        }
        if let Some(w) = &self.watch {
            // SAFETY: as above.
            unsafe { std::ptr::copy_nonoverlapping(from, w.shadow().as_mut_ptr().add(off), n) };
        }
    }

    fn said(&self, n: usize, began: Option<Instant>) {
        self.sent[lane()].0.fetch_add(ONE + n as u64, Relaxed);
        if let Some(began) = began {
            self.large.fetch_add(n as u64, Relaxed);
            self.ns.fetch_add(began.elapsed().as_nanos() as u64, Relaxed);
        }
    }

    /// The pages of 4 KiB with bytes that are others now than the engine last said, with a mark of what is in them.
    fn open(&self, w: &Watch) -> Vec<(usize, u64)> {
        let shadow = w.shadow();
        // SAFETY: mapped for as long as this lives; that others write to it meanwhile is what is looked for.
        let own = unsafe { std::slice::from_raw_parts(self.own as *const u8, self.len) };
        let pages = own.chunks(PAGE).zip(shadow.chunks(PAGE)).enumerate().filter(|(_, (a, b))| a != b);
        pages
            .map(|(i, (a, _))| {
                let mut mark = DefaultHasher::new();
                mark.write(a);
                (i * PAGE, mark.finish())
            })
            .collect()
    }

    /// Looks at all of it, for [`Self::forgotten`] some frames later. (There are such pages at any time: what the engine is writing for the
    /// next frame.)
    pub(crate) fn look(&self) {
        if let Some(w) = &self.watch {
            let now = self.open(w);
            *w.open.lock().unwrap_or_else(|e| e.into_inner()) = now;
        }
    }

    /// Stretches (address, length) of pages that hold what they held when last looked at, and the engine still did not say so.
    pub(crate) fn forgotten(&self) -> Vec<(usize, usize)> {
        let Some(w) = &self.watch else { return Vec::new() };
        let before: HashMap<_, _> = std::mem::take(&mut *w.open.lock().unwrap_or_else(|e| e.into_inner())).into_iter().collect();
        let mut all: Vec<(usize, usize)> = Vec::new();
        for (at, _) in self.open(w).into_iter().filter(|(at, mark)| before.get(at) == Some(mark)) {
            match all.last_mut() {
                Some((from, len)) if *from + *len == self.own + at => *len += PAGE,
                _ => all.push((self.own + at, PAGE)),
            }
        }
        all
    }

    /// Whether what the engine never said is looked for.
    pub(crate) fn watched(&self) -> bool {
        self.watch.is_some()
    }

    /// The bytes of a stretch of memory that are others now than the engine last said; what lies less than two lines apart is one.
    pub(crate) fn unsaid_of(&self, at: usize, bytes: usize) -> Vec<Unsaid> {
        let (from, to) = (at.max(self.own), at.saturating_add(bytes).min(self.own + self.len));
        let Some(w) = self.watch.as_ref().filter(|_| from < to) else { return Vec::new() };
        let shadow = w.shadow();
        // SAFETY: as in [`Self::open`].
        let own = unsafe { std::slice::from_raw_parts(from as *const u8, to - from) };
        let mut all: Vec<Unsaid> = Vec::new();
        for (i, _) in own.iter().zip(&shadow[from - self.own..to - self.own]).enumerate().filter(|(_, (a, b))| a != b) {
            match all.last_mut() {
                Some((first, len, n)) if from + i < *first + *len + 2 * LINE => (*len, *n) = (from + i + 1 - *first, *n + 1),
                _ => all.push((from + i, 1, 1)),
            }
        }
        all
    }

    /// The place in the engine's code said it is done with some bytes, if that is looked for.
    pub(crate) fn said_by(&self, by: impl FnOnce() -> usize, bytes: usize) {
        if let Some(w) = &self.watch {
            let by = by();
            let mut who = w.who.lock().unwrap_or_else(|e| e.into_inner());
            let (n, sum) = who.entry(by).or_default();
            (*n, *sum) = (*n + 1, *sum + bytes as u64);
        }
    }

    /// Who said so since the last time, the most bytes first: place in the code, how often, and of how many bytes.
    pub(crate) fn who(&self) -> Vec<(usize, u64, u64)> {
        let Some(w) = &self.watch else { return Vec::new() };
        let who = std::mem::take(&mut *w.who.lock().unwrap_or_else(|e| e.into_inner()));
        let mut all: Vec<_> = who.into_iter().map(|(by, (n, bytes))| (by, n, bytes)).collect();
        all.sort_by_key(|(_, _, bytes)| std::cmp::Reverse(*bytes));
        all
    }

    /// Its bytes.
    pub(crate) fn len(&self) -> usize {
        self.len
    }

    /// For the log.
    pub(crate) fn line(&self) -> String {
        let sent: u64 = self.sent.iter().map(|c| c.0.swap(0, Relaxed)).sum();
        let [large, ns, new, always, again] = [&self.large, &self.ns, &self.new, &self.wary, &self.again].map(|c| c.swap(0, Relaxed));
        let wary = self.known.as_ref().map_or(0, |k| k.wary.iter().filter(|w| w.load(Relaxed)).count() * MARKED);
        let all = if self.known.as_ref().is_some_and(|k| k.all.load(Relaxed)) { ", and there is a view of it all" } else { "" };
        format!(
            "{} stretches the engine was done with since the last line ({} MiB) copied there, the large ones ({} MiB, {} of them new to the card, {} because it may write there) in {:.1} ms, \
             {again} blocks of them again because somebody was at work there; {} KiB the card may write itself{all}",
            sent / ONE,
            (sent % ONE) >> 20,
            large >> 20,
            new >> 20,
            always >> 20,
            ns as f64 / 1e6,
            wary >> 10
        )
    }
}

/// Copies to the card what differs from what `sent` says went there last: whole pieces of [`MARKED`] bytes, at most a [`BLOCK`], both on such a piece.
/// `any`: it is not known what is there. Says how many bytes went; none: they could not be read, and nothing is known of `sent` any more.
///
/// # Safety
/// `from` is readable and `to` writable for `sent.len()` pieces; they do not overlap.
pub(crate) unsafe fn send_new(marks: Marks, from: *const u8, to: *mut u8, sent: &mut [u64], any: bool) -> Option<usize> {
    debug_assert!(sent.len() <= BLOCK / MARKED && (from as usize).is_multiple_of(MARKED) && (to as usize).is_multiple_of(LINE));
    let mut now = [0u64; BLOCK / MARKED];
    let now = &mut now[..sent.len()];
    if !any && !marks(from, now) {
        sent.fill(0);
        return None;
    }
    let (mut at, mut bytes) = (0, 0);
    while at < sent.len() {
        if !any && sent[at] == now[at] {
            at += 1;
            continue;
        }
        let most = (at + TAKE / MARKED).min(sent.len());
        let end = (at + 1..most).find(|&i| !any && sent[i] == now[i]).unwrap_or(most);
        // (Taken once, as in [`Cached::changed`]: the mark is of what goes.)
        let sure = TAKEN.with_borrow_mut(|taken| {
            let taken = &mut taken.0[..(end - at) * MARKED];
            // SAFETY: the caller's.
            unsafe {
                std::ptr::copy_nonoverlapping(from.add(at * MARKED), taken.as_mut_ptr(), taken.len());
                let sure = marks(taken.as_ptr(), &mut sent[at..end]);
                send(taken.as_ptr(), to.add(at * MARKED), taken.len());
                sure
            }
        });
        if !sure {
            sent[at..end].fill(0);
        }
        bytes += (end - at) * MARKED;
        at = end;
    }
    Some(bytes)
}

/// Copies into memory of the card's that the processor writes: whole lines past the caches, as that memory takes them best.
///
/// # Safety
/// Both are `bytes` long, do not overlap, and lie alike within a [`LINE`].
unsafe fn send(from: *const u8, to: *mut u8, bytes: usize) {
    let head = (from as usize).wrapping_neg() % LINE;
    let head = head.min(bytes);
    let lines = (bytes - head) / LINE * LINE;
    // SAFETY: the caller's; the parts lie one behind the other. (The game itself needs a processor with AVX2.)
    unsafe {
        std::ptr::copy_nonoverlapping(from, to, head);
        lines_of(from.add(head), to.add(head), lines);
        std::ptr::copy_nonoverlapping(from.add(head + lines), to.add(head + lines), bytes - head - lines);
        std::arch::x86_64::_mm_sfence();
    }
}

/// # Safety
/// As [`send`], with both on a line and whole lines of bytes.
#[target_feature(enable = "avx")]
unsafe fn lines_of(from: *const u8, to: *mut u8, bytes: usize) {
    use std::arch::x86_64::{_mm256_load_si256, _mm256_stream_si256};
    for at in (0..bytes).step_by(LINE) {
        // SAFETY: the caller's.
        unsafe {
            let (a, b) = (_mm256_load_si256(from.add(at).cast()), _mm256_load_si256(from.add(at + 32).cast()));
            _mm256_stream_si256(to.add(at).cast(), a);
            _mm256_stream_si256(to.add(at + 32).cast(), b);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[repr(align(64))]
    struct Memory([u8; 1 << 14]);

    #[test]
    fn exactly_what_the_engine_names_is_copied() {
        let (mut own, mut card) = (Box::new(Memory([0; 1 << 14])), Box::new(Memory([0; 1 << 14])));
        own.0.iter_mut().enumerate().for_each(|(i, b)| *b = (i * 7 % 251 + 1) as u8);
        let at = own.0.as_ptr() as usize;
        // The memory in here begins a line into the test's and ends a line before its end.
        let (from, len) = (at + LINE, own.0.len() - 2 * LINE);
        // SAFETY: the test's memory, which outlives it.
        let mut c = unsafe { Cached::new(from, card.0.as_mut_ptr() as usize + LINE, len) };
        c.watch = Some(Watch::new(len));
        let mut must = vec![0u8; own.0.len()];
        // Within a line, over the edge of one, whole ones, many with a piece at both ends, and nothing.
        for (off, n) in [(70, 5), (190, 10), (256, 128), (1001, 3333), (5000, 0)] {
            // SAFETY: as above.
            assert_eq!(unsafe { c.written_back(at + off, n) }, n != 0);
            must[off..off + n].copy_from_slice(&own.0[off..off + n]);
            assert!(card.0[..] == must[..], "{off}+{n}");
        }
        // What begins before the memory or ends behind it: the part inside. What lies outside: nothing.
        let end = own.0.len();
        for (off, n, inside) in [(0, 80, LINE..80), (end - 100, 100, end - 100..end - LINE), (0, LINE, 0..0), (end - LINE, 64, 0..0)] {
            // SAFETY: as above.
            assert_eq!(unsafe { c.written_back(at + off, n) }, !inside.is_empty());
            must[inside.clone()].copy_from_slice(&own.0[inside]);
            assert!(card.0[..] == must[..], "{off}+{n}");
        }
        let line = c.line();
        assert!(line.starts_with("6 stretches the engine was done with since the last line (0 MiB)"), "{line}");
        assert!(c.line().starts_with("0 stretches"));
        // Everything said: nothing is missing. A byte written and not said: its page is.
        // SAFETY: as above.
        unsafe { c.written_back(from, len) };
        c.look();
        assert_eq!((c.forgotten(), c.unsaid_of(from, len)), (vec![], vec![]));
        for i in [5000, 5007, 5200] {
            own.0[LINE + i] ^= 1;
        }
        assert_eq!(c.unsaid_of(from, len), vec![(from + 5000, 8, 2), (from + 5200, 1, 1)]);
        assert_eq!((c.unsaid_of(from + 4990, 10), c.unsaid_of(from + 5001, 100)), (vec![], vec![(from + 5007, 1, 1)]));
        // Two pages with something new, one of which goes on changing: the other was forgotten.
        own.0[LINE + 9000] ^= 1;
        c.look();
        own.0[LINE + 9001] ^= 1;
        assert_eq!((c.forgotten(), c.forgotten()), (vec![(from + 4096, 4096)], vec![]));
        // Who said what, once.
        [(7, 100), (9, 5000), (7, 200)].into_iter().for_each(|(by, n)| c.said_by(|| by, n));
        assert_eq!((c.who(), c.who()), (vec![(9, 1, 5000), (7, 2, 300)], vec![]));
    }

    /// Somebody changes a word and is done with it between the moment a block is read and the one it is written to the card.
    #[test]
    fn the_newest_bytes_stay_whoever_copies_last() {
        const LEN: usize = 3 * BLOCK + 4096;
        let room = || vec![0u64; LEN / 8 + 8];
        let (own, card) = (room(), room());
        let line = |v: &[u64]| (v.as_ptr() as usize).next_multiple_of(LINE);
        let (from, to) = (line(&own), line(&card));
        // SAFETY: the test's memory, which outlives it.
        let c = unsafe { Cached::new(from, to, LEN) };
        let words = |at: usize| (0..LEN / 4).map(move |i| unsafe { ((at + 4 * i) as *const u32).read_volatile() });
        let word = |off: usize, value: u32| unsafe { ((from + off) as *mut u32).write_volatile(value) };
        let blocks = Mutex::new(Vec::new());
        // SAFETY: as above, for all of these; nobody but this thread is there.
        c.whole(from, LEN, |at, off, n| unsafe {
            let read = std::slice::from_raw_parts(at, n).to_vec();
            let mut blocks = blocks.lock().unwrap();
            blocks.push(off / BLOCK);
            match blocks[..] {
                // In the block at work: twice, so that it is copied three times. In one that comes later, and in one that is over.
                [0] | [0, 0] => (word(8, 5 + blocks.len() as u32), c.written_back(from + 8, 4)),
                [0, 0, 0] => (word(BLOCK + 8, 8), c.written_back(from + BLOCK + 8, 4)),
                [0, 0, 0, 1] => (word(12, 9), c.written_back(from + 12, 4)),
                _ => ((), true),
            };
            std::ptr::copy_nonoverlapping(read.as_ptr(), (to + off) as *mut u8, n);
        });
        assert_eq!(*blocks.lock().unwrap(), [0, 0, 0, 1, 2, 3]);
        assert_eq!(words(to).take(4).collect::<Vec<_>>(), [0, 0, 7, 9]);
        assert!(words(from).eq(words(to)), "old bytes over new ones");
        let line = c.line();
        assert!(line.starts_with("5 stretches") && line.contains(", 2 blocks of them again"), "{line}");
        // A stretch within: just that.
        // SAFETY: as above.
        unsafe {
            (0..LEN / 4).for_each(|i| ((from + 4 * i) as *mut u32).write(77));
            c.written_back_whole(from + BLOCK - 100, BLOCK + 200);
        }
        let there: Vec<_> = words(to).enumerate().filter(|(_, w)| *w == 77).map(|(i, _)| i).collect();
        assert_eq!((there[0], there.len(), there[there.len() - 1]), ((BLOCK - 100) / 4, (BLOCK + 200) / 4, (2 * BLOCK + 100) / 4 - 1));
    }

    /// Any mark will do here: that of [`MARKED`] bytes, never 0.
    fn marks(at: *const u8, marks: &mut [u64]) -> bool {
        for (i, mark) in marks.iter_mut().enumerate() {
            let mut h = DefaultHasher::new();
            // SAFETY: the test's memory.
            h.write(unsafe { std::slice::from_raw_parts(at.add(i * MARKED), MARKED) });
            *mark = h.finish() | 1;
        }
        true
    }

    /// The job sends what is new, and the card has every byte after it: whoever sent some in between, and where the card writes.
    #[test]
    fn a_job_sends_only_what_the_card_does_not_have() {
        const LEN: usize = 2 * BLOCK + 4096;
        let room = || vec![0u64; LEN / 8 + 32];
        let (own, card) = (room(), room());
        let line = |v: &[u64]| (v.as_ptr() as usize).next_multiple_of(MARKED);
        let (from, to) = (line(&own), line(&card));
        // SAFETY: the test's memory, which outlives it.
        let mut c = unsafe { Cached::new(from, to, LEN) };
        c.marked_by(Some(marks));
        let bytes = |at: usize| unsafe { std::slice::from_raw_parts(at as *const u8, LEN) }.to_vec();
        let write = |off: usize, value: u8| unsafe { ((from + off) as *mut u8).write_volatile(value) };
        let sent = |off: usize, n: usize| {
            c.new.store(0, Relaxed);
            // SAFETY: as above.
            unsafe { c.written_back_whole(from + off, n) };
            c.new.load(Relaxed) as usize
        };
        (0..LEN).for_each(|i| write(i, (i % 251) as u8));
        assert_eq!((sent(0, LEN), sent(0, LEN)), (LEN, 0));
        assert!(bytes(from) == bytes(to));
        // Two pieces beside each other and one in the block after; then nothing is new again.
        [300, 700, BLOCK + 9].into_iter().for_each(|i| write(i, 255));
        assert_eq!((sent(0, LEN), sent(0, LEN)), (3 * MARKED, 0));
        // What somebody else sends is not known afterwards.
        write(5000, 254);
        // SAFETY: as above.
        assert!(unsafe { c.written_back(from + 5000, 4) });
        assert_eq!((sent(0, LEN), sent(0, LEN)), (MARKED, 0));
        // Ends that are no whole piece go every time.
        assert_eq!((sent(100, 1000), sent(100, 1000)), (156 + 76, 156 + 76));
        assert_eq!(sent(0, LEN), 2 * MARKED);
        // The card writes: its place goes every time from then on, though the bytes here are the same.
        c.card_writes(from + 2 * MARKED + 10, 4);
        unsafe { ((to + 2 * MARKED + 10) as *mut u8).write_volatile(77) };
        assert_eq!((sent(0, LEN), sent(0, LEN)), (MARKED, MARKED));
        assert!(bytes(from) == bytes(to));
        // A view of all of it says nothing of any place; what the card does write is found.
        c.card_writes(from, LEN);
        assert_eq!(sent(0, LEN), MARKED);
        assert_eq!(c.overwritten(LEN), vec![]);
        [10 * MARKED + 3, 11 * MARKED, 40 * MARKED].into_iter().for_each(|i| unsafe { ((to + i) as *mut u8).write_volatile(!((to + i) as *const u8).read_volatile()) });
        assert_eq!(c.overwritten(LEN), vec![], "it looks again before it says so");
        assert_eq!(c.overwritten(LEN), vec![(10 * MARKED, 2 * MARKED), (40 * MARKED, MARKED)]);
    }

    /// Threads change words and say so, or leave it to the next job, while jobs copy: in the end the card has all of it.
    #[test]
    fn nothing_is_lost_between_threads_and_jobs() {
        const LEN: usize = 2 * BLOCK;
        let room = || vec![0u64; LEN / 8 + 32];
        let (own, card) = (room(), room());
        let line = |v: &[u64]| (v.as_ptr() as usize).next_multiple_of(MARKED);
        let (from, to) = (line(&own), line(&card));
        // SAFETY: the test's memory, which outlives it.
        let mut c = unsafe { Cached::new(from, to, LEN) };
        c.marked_by(Some(marks));
        let c = &c;
        let all = |at: usize| unsafe { std::slice::from_raw_parts(at as *const u8, LEN) }.to_vec();
        for round in 0..20u32 {
            std::thread::scope(|s| {
                for t in 0..6usize {
                    s.spawn(move || {
                        for i in 0..3000usize {
                            // (Words of its own: neighbours in a line belong to others.)
                            let off = (i * 7919 % (LEN / 64)) * 64 + 4 * t;
                            // SAFETY: as above.
                            unsafe {
                                ((from + off) as *mut u32).write_volatile(round * 3000 + i as u32);
                                c.written_back(from + off, 4);
                            }
                        }
                    });
                }
                // SAFETY: as above.
                s.spawn(move || (0..20).for_each(|_| unsafe { c.written_back_whole(from, LEN) }));
            });
            assert!(all(from) == all(to), "round {round}");
        }
    }

    /// Words go back and forth between two values and nobody says so, while two jobs at a time copy, each on several threads. The next job after that has it
    /// all, though most of it is taken for known.
    #[test]
    fn what_is_known_is_what_was_sent() {
        const LEN: usize = 5 * BLOCK + 4096;
        let room = || vec![0u64; LEN / 8 + 32];
        let (own, card) = (room(), room());
        let line = |v: &[u64]| (v.as_ptr() as usize).next_multiple_of(MARKED);
        let (from, to) = (line(&own), line(&card));
        // SAFETY: the test's memory, which outlives it.
        let mut c = unsafe { Cached::new(from, to, LEN) };
        c.marked_by(Some(marks));
        let c = &c;
        let pieces = c.pieces_of(from + 100, LEN - 200, BLOCK);
        assert_eq!((pieces.len(), pieces[0], pieces.iter().map(|p| p.1).sum::<usize>()), (6, (from + 100, BLOCK - 100), LEN - 200));
        assert!(pieces.windows(2).all(|p| p[0].0 + p[0].1 == p[1].0));
        let pieces = c.pieces_of(from, LEN, BLOCK);
        // SAFETY: as above.
        let job = || super::super::helpers::with(3, pieces.len(), &|i| unsafe { c.written_back_whole(pieces[i].0, pieces[i].1) });
        for round in 0..60u32 {
            std::thread::scope(|s| {
                for t in 0..4usize {
                    s.spawn(move || {
                        for i in 0..20_000usize {
                            let off = (i * 7919 % (LEN / 64)) * 64 + 4 * t;
                            // SAFETY: as above.
                            unsafe { ((from + off) as *mut u32).write_volatile((i as u32 / 777 + round) & 1) };
                        }
                    });
                }
                (0..2).for_each(|_| _ = s.spawn(|| (0..10).for_each(|_| job())));
            });
            job();
            // SAFETY: as above; nobody writes now.
            let all = |at: usize| unsafe { std::slice::from_raw_parts(at as *const u8, LEN) };
            assert!(all(from) == all(to), "round {round}");
            assert_eq!((c.overwritten(LEN), c.overwritten(LEN)), (vec![], vec![]), "round {round}");
        }
    }
}
