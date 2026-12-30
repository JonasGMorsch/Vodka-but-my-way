// VODKA Continued, 2026-12-27. Empty a heap only when each of its textures has a stretch in the others (awwab12).
//! The card's side of the files' textures (`docs/PC_RENDER.md`, "The files' textures"): memory for them, the textures ([`Tex`]), room in which the
//! processor lays their rows out ([`Card::lay`]), and the queue that copies those ([`Worker`]).
//!
//! Nobody writes to such a texture once it can be seen. So it lies in the layout COMMON for good: the copying queue writes it there and every
//! program reads it there, without a barrier. Its memory is a stretch of a heap, in steps of 4 KiB for small textures and of 64 KiB for all
//! others. A stretch is looked for from the first heap on, so that the last ones run empty and can go. When much of the heaps is free and none is
//! empty, the textures of the emptiest move into the others ([`Card::choose`]): a texture is the same one wherever it lies ([`Tex`], [`Made`]).

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::mem::ManuallyDrop;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Condvar, LazyLock, Mutex, MutexGuard, RwLock, Weak};
use std::time::{Duration, Instant};

use larp_formats::texture::Layout;
use windows::Win32::Foundation::HANDLE;
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory2, DXGI_CREATE_FACTORY_FLAGS, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, DXGI_QUERY_VIDEO_MEMORY_INFO, IDXGIAdapter3, IDXGIFactory4};
use windows::Win32::System::Threading::{CreateEventW, SetEvent, WaitForMultipleObjects};
use windows::core::Interface;

use super::decode::{self, family, members, pc_format, typeless};
use super::files_tiles::{self as tiles, Key, Read, Rows};
use super::slow::{self, On};
use super::space::buffer_desc;
use crate::d3d::err;

/// Steps in which memory is dealt out: to textures whose finest level is small, and to all others.
const STEP: [u64; 2] = [4 << 10, 64 << 10];
/// Bytes of a heap for either. (A larger texture gets one of its own size.)
const HEAP: [u64; 2] = [4 << 20, 32 << 20];
/// So many of either are made before somebody wants them ([`Card::work_ahead`]).
const SPARES: [usize; 2] = [8, 4];
/// `LARP_PC_TEXTURE_SPARES=<small>,<large>`: how many heaps of either kind to keep made ahead.
fn spare_count(kind: usize) -> usize {
    static SET: LazyLock<[usize; 2]> = LazyLock::new(|| {
        let mut out = SPARES;
        if let Ok(v) = std::env::var("LARP_PC_TEXTURE_SPARES") {
            let mut parts = v.split(',');
            if let Some(a) = parts.next().and_then(|s| s.trim().parse().ok()) {
                out[0] = a;
            }
            if let Some(b) = parts.next().and_then(|s| s.trim().parse().ok()) {
                out[1] = b;
            }
        }
        out
    });
    SET[kind]
}
/// So many of either while the card is short of memory, with `LARP_PC_SPARES_WHEN_SHORT=1` (40 MiB in all). Without it there are none then, and every texture
/// that finds no room makes a heap itself: on a full card Windows has to put something away first, and whoever waits for the texture waits for that.
const SPARES_SHORT: [usize; 2] = [2, 1];
fn spares_wanted(kind: usize, short: bool) -> usize {
    static KEEPS: super::live::Live = super::live::Live::new("LARP_PC_SPARES_WHEN_SHORT");
    match short {
        false => spare_count(kind),
        true if KEEPS.get() == Some(1) => SPARES_SHORT[kind].min(spare_count(kind)),
        true => 0,
    }
}
/// `LARP_PC_HOLD_MIB=<n>`, to test with: so much of the card's memory is taken at the start and never used or given back, as if another program had it. What
/// a full card does to the game cannot be seen otherwise where it is not full (a browser is enough for that on a card of 16 GB).
fn hold(device: &ID3D12Device) {
    let Some(mib) = std::env::var("LARP_PC_HOLD_MIB").ok().and_then(|v| v.trim().parse::<u64>().ok()).filter(|&n| n > 0) else { return };
    let desc = D3D12_HEAP_DESC {
        SizeInBytes: 64 << 20,
        Properties: D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() },
        Flags: D3D12_HEAP_FLAG_ALLOW_ONLY_NON_RT_DS_TEXTURES | D3D12_HEAP_FLAG_CREATE_NOT_ZEROED,
        ..Default::default()
    };
    let mut held = 0;
    for _ in 0..mib.div_ceil(64) {
        let mut heap: Option<ID3D12Heap> = None;
        // SAFETY: a plain creation.
        if unsafe { device.CreateHeap(&desc, &mut heap) }.is_err() {
            break;
        }
        let Some(heap) = heap else { break };
        super::card::stays(device, &heap, true);
        std::mem::forget(heap);
        held += 64;
    }
    tracing::warn!("PC renderer: {held} MiB of the card's memory are held for a test (LARP_PC_HOLD_MIB)");
}
/// A heap with nothing in it stays so long.
const KEPT: Duration = Duration::from_secs(5);
/// Textures that move at a time, and their bytes; the same when the card is short of memory.
const MOVES: [(usize, u64); 2] = [(48, 8 << 20), (256, 48 << 20)];
/// A heap that is not empty after so long is used again, and left alone for a while.
const STUBBORN: Duration = Duration::from_secs(3);
const REST: Duration = Duration::from_secs(20);
/// The card is short of memory when Windows lets us have less than so much more.
const SHORT: u64 = 768 << 20;
/// Rows are laid out in buffers of so many bytes, of which there are so many while the card is busy with some.
const CHUNK: u64 = 16 << 20;
const CHUNKS: usize = 16;
/// Buffers for rows that nobody has used for a while go, but for these.
const CHUNKS_KEPT: usize = 2;
/// Bytes of rows the card gets in one go, and textures: what is wanted at once waits for no more than that. (Was 64 MiB. 16, and that what somebody waits
/// for goes first ([`ahead`]), are VIctory Bogdy's, 3.2 DELUXE, GPL-3.0-or-later: the last of 430 textures was waited for 2 ms and not 8, they say.)
const AT_ONCE: u64 = 16 << 20;
const TEXTURES_AT_ONCE: usize = 256;
/// So many lists are on their way at most; what comes meanwhile goes into the next one together. (Some drivers are through with no more than about 200
/// lists a second, however little is in them: with one for each texture thousands wait there, and textures come many seconds late. Darner's 5e90df53,
/// GPL-3.0-or-later.) `LARP_PC_COPY_LISTS=<n>`: another number, 0: as many as there is something for.
const FLYING: usize = 3;

fn flying() -> usize {
    static MOST: LazyLock<usize> = LazyLock::new(|| match std::env::var("LARP_PC_COPY_LISTS").ok().and_then(|v| v.trim().parse().ok()) {
        Some(0) => usize::MAX,
        n => n.unwrap_or(FLYING),
    });
    *MOST
}
/// Whether whoever lays a texture's rows out makes it, too (`LARP_PC_TEXTURES_EARLY=0`: the thread that sends them does, as it did).
fn early() -> bool {
    static ON: LazyLock<bool> = LazyLock::new(|| std::env::var("LARP_PC_TEXTURES_EARLY").map_or(true, |v| v.trim() != "0"));
    *ON
}

/// Bytes of rows in one list. `LARP_PC_FILES_AT_ONCE_MIB=<n>` (live): another number.
fn at_once() -> u64 {
    static MOST: super::live::Live = super::live::Live::new("LARP_PC_FILES_AT_ONCE_MIB");
    MOST.get().map_or(AT_ONCE, |m| m.clamp(1, 4096) << 20)
}

/// Bytes of rows the card gets in one frame for textures that show nothing yet; 0: all at once. For a trial: with a new scene hundreds of MiB come in a
/// few frames. `LARP_PC_NEW_MIB=<n>` (live).
fn new_a_frame() -> u64 {
    static SET: super::live::Live = super::live::Live::new("LARP_PC_NEW_MIB");
    SET.get().map_or(0, |n| n.min(4096) << 20)
}

/// Which jobs go before all others, for somebody stands still for them: those of the handles that are waited for, and what they build on: whatever comes
/// before one for the same handle, and whatever fills a texture it takes levels from, or is. Of each job its handle, its texture and the one it takes
/// levels from. `LARP_PC_WAITED_FIRST=0` (live): none, each in its turn as before.
fn ahead(jobs: &[(u64, usize, Option<usize>)], waited: &[u64]) -> Vec<bool> {
    let mut goes = vec![false; jobs.len()];
    if !jobs.iter().any(|j| waited.contains(&j.0)) {
        return goes;
    }
    let (mut handles, mut textures) = (Vec::new(), Vec::new());
    for (&(handle, into, from), goes) in jobs.iter().zip(&mut goes).rev() {
        *goes = waited.contains(&handle) || handles.contains(&handle) || textures.contains(&into);
        if *goes {
            handles.push(handle);
            textures.push(into);
            textures.extend(from);
        }
    }
    goes
}
/// Bytes of rows the card gets in one frame for textures that are shown already and become finer: they keep the levels they have until then. When the
/// camera begins to move hundreds come at once, and the copies took the card 5.5 ms a frame beside its drawing, where 1.4 are usual. If much waits
/// it is a [`BEHIND`]th of that. (After Tequila's cap, GPL-3.0-or-later; there 48 MiB.) `LARP_PC_FINER_MIB=<n>`: another number; 0: all at once, as before.
const FINER_A_FRAME: u64 = 16 << 20;
const BEHIND: u64 = 24;
/// More than any frame gets: nothing is held.
const MANY: u64 = 4096 << 20;
fn finer_a_frame() -> u64 {
    static SET: super::live::Live = super::live::Live::new("LARP_PC_FINER_MIB");
    match SET.get() {
        Some(0) => u64::MAX / 4,
        Some(n) => n.min(4096) << 20,
        None => FINER_A_FRAME,
    }
}
/// When no frame begins for so long, as while the game loads, the next is taken to have begun.
const FRAME_MOST: Duration = Duration::from_millis(250);
/// Where the card wants a level's rows to begin.
const PLACEMENT: u64 = D3D12_TEXTURE_DATA_PLACEMENT_ALIGNMENT as u64;
const PITCH: u32 = D3D12_TEXTURE_DATA_PITCH_ALIGNMENT;
/// How long the worker sleeps when there is nothing to do, and how often it tidies up.
const NAP: Duration = Duration::from_millis(100);
const TIDY: Duration = Duration::from_millis(250);

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// What nobody has of a heap, in stretches that do not touch.
#[derive(Clone, Default)]
struct Stretches {
    free: BTreeMap<u64, u64>,
    longest: u64,
}

impl Stretches {
    fn of(bytes: u64) -> Stretches {
        Stretches { free: BTreeMap::from([(0, bytes)]), longest: bytes }
    }

    /// The shortest one that is long enough, or its beginning.
    fn take(&mut self, bytes: u64) -> Option<u64> {
        if self.longest < bytes {
            return None;
        }
        let (&at, &len) = self.free.iter().filter(|(_, len)| **len >= bytes).min_by_key(|(at, len)| (**len, **at))?;
        self.free.remove(&at);
        if len > bytes {
            self.free.insert(at + bytes, len - bytes);
        }
        if len == self.longest {
            self.longest = self.free.values().copied().max().unwrap_or(0);
        }
        Some(at)
    }

    fn give(&mut self, at: u64, bytes: u64) {
        let (mut at, mut len) = (at, bytes);
        if let Some((&before, &its)) = self.free.range(..at).next_back()
            && before + its == at
        {
            self.free.remove(&before);
            (at, len) = (before, its + len);
        }
        if let Some(its) = self.free.remove(&(at + len)) {
            len += its;
        }
        self.free.insert(at, len);
        self.longest = self.longest.max(len);
    }
}

/// Whether there is a stretch for each of these in the heaps `others`, dealt out as [`Card::take`] does. (That enough is free in all says little: it
/// may lie in short stretches. What finds none gets a new heap, which is the emptiest then and is chosen next, and so on for good.)
fn all_fit(sizes: &[u64], mut others: Vec<Stretches>) -> bool {
    sizes.iter().all(|&bytes| others.iter_mut().any(|s| s.take(bytes).is_some()))
}

struct Heap {
    heap: ID3D12Heap,
    bytes: u64,
    used: u64,
    stretches: Stretches,
    /// What lies in it, by where it begins.
    of: BTreeMap<u64, Weak<Tex>>,
    /// Nobody has anything of it since then.
    empty: Option<Instant>,
    /// It is to become empty, since then: nothing new goes into it.
    closing: Option<Instant>,
    /// That came to nothing, then.
    rests: Option<Instant>,
}

impl Heap {
    /// How long the stretches of its textures are: up to where the next one or a free one begins. (What nobody has any more does not move.)
    fn taken(&self) -> Vec<u64> {
        let ends = |at: u64| {
            let next = self.of.range(at + 1..).next().map_or(self.bytes, |(&n, _)| n);
            self.stretches.free.range(at..).next().map_or(next, |(&f, _)| f.min(next))
        };
        self.of.iter().filter(|(_, t)| t.strong_count() > 0).map(|(&at, _)| ends(at) - at).collect()
    }
}

/// A stretch of a heap: of which kind and number, where, and how long.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Place {
    kind: usize,
    heap: usize,
    at: u64,
    bytes: u64,
}

/// Where a texture lies. Its memory goes back when the last who holds this lets go: whoever shows the resource, or has it in a list, does.
pub(super) struct Made {
    card: Arc<Card>,
    pub(super) resource: ID3D12Resource,
    place: Place,
}

impl Drop for Made {
    fn drop(&mut self) {
        // (Letting go of many takes a while: the worker does, the resource first.)
        lock(&self.card.graves).push((self.resource.clone(), self.place));
    }
}

enum Stand {
    New,
    There(Arc<Made>),
    /// The card would not.
    Failed,
}

/// A texture of the files' on the card, with the levels from one on.
pub(super) struct Tex {
    me: Weak<Tex>,
    card: Arc<Card>,
    desc: D3D12_RESOURCE_DESC1,
    casts: Vec<DXGI_FORMAT>,
    /// Bytes of its finest level.
    finest: u64,
    /// The file's level that is its first one, the first of the file's that is filled, and how many it has.
    pub(super) base: u32,
    pub(super) held: u32,
    pub(super) levels: u32,
    made: Mutex<Stand>,
    /// The card has been told what to fill it with.
    filled: AtomicBool,
    /// Handles that have shown it. (Some do not any more.)
    pub(super) by: Mutex<Vec<u64>>,
}

impl Tex {
    /// For the levels of `key` from `first` on. The card is asked for it when somebody needs it.
    pub(super) fn new(card: &Arc<Card>, key: &Key, layout: &Layout, first: u32) -> Arc<Tex> {
        let l = &layout.desc;
        let held = first.min(l.mips - 1);
        let top = |n: u32| (n >> held).max(1);
        // (Some cards want whole blocks in the first level.)
        let broken = l.block > 1 && (!top(l.width).is_multiple_of(l.block) || !top(l.height).is_multiple_of(l.block));
        let base = if broken && !card.broken_blocks { 0 } else { held };
        let format = pc_format(key[8]);
        let casts = if typeless(format) { Vec::new() } else { members(format).filter(|&m| m != format).map(|m| DXGI_FORMAT(m as i32)).collect() };
        let depth = if tiles::volume(layout) { (l.depth >> base).max(1) } else { l.depth.max(1) };
        let desc = D3D12_RESOURCE_DESC1 {
            Dimension: D3D12_RESOURCE_DIMENSION(key[0] as i32),
            Width: u64::from((l.width >> base).max(1)),
            Height: (l.height >> base).max(1),
            DepthOrArraySize: depth as u16,
            MipLevels: (l.mips - base) as u16,
            Format: DXGI_FORMAT(format as i32),
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Layout: D3D12_TEXTURE_LAYOUT_UNKNOWN,
            ..Default::default()
        };
        let finest = Rows::of(layout, base, 1).bytes();
        Arc::new_cyclic(|me| Tex {
            me: me.clone(),
            card: card.clone(),
            desc,
            casts,
            finest,
            base,
            held,
            levels: l.mips - base,
            made: Mutex::new(Stand::New),
            filled: AtomicBool::new(false),
            by: Mutex::default(),
        })
    }

    pub(super) fn format(&self) -> u32 {
        self.desc.Format.0 as u32
    }

    /// Where it lies now; it is made if it was not. `None`: the card would not.
    pub(super) fn there(&self) -> Option<Arc<Made>> {
        let mut made = lock(&self.made);
        if let Stand::New = *made {
            *made = self.make().map_or(Stand::Failed, Stand::There);
        }
        if let Stand::There(m) = &*made { Some(m.clone()) } else { None }
    }

    /// Bytes of its memory (0 while it has none).
    pub(super) fn bytes(&self) -> u64 {
        if let Stand::There(m) = &*lock(&self.made) { m.place.bytes } else { 0 }
    }

    fn make(&self) -> Option<Arc<Made>> {
        let began = Instant::now();
        let made = self.placed().map_err(|why| self.card.failed(&format!("a texture of a file's: {why}"))).ok();
        let c = &self.card.counts;
        c.making.fetch_add(began.elapsed().as_micros() as u64, Relaxed);
        slow::spent(On::Making, began.elapsed());
        slow::span(began, "makes a texture", String::new);
        if let Some(m) = &made {
            c.made.fetch_add(1, Relaxed);
            c.alive.fetch_add(1, Relaxed);
            c.alive_bytes.fetch_add(m.place.bytes, Relaxed);
        }
        made.map(Arc::new)
    }

    fn placed(&self) -> Result<Made, String> {
        let device = &self.card.device;
        let ask = |alignment: u64| {
            let desc = D3D12_RESOURCE_DESC1 { Alignment: alignment, ..self.desc };
            (self.card.size(&desc), desc)
        };
        let small = (self.finest <= STEP[1]).then(|| ask(STEP[0])).filter(|(i, _)| i.Alignment == STEP[0] && i.SizeInBytes < HEAP[0]);
        let kind = usize::from(small.is_none());
        let (info, desc) = small.unwrap_or_else(|| ask(0));
        if info.SizeInBytes == u64::MAX {
            return Err(format!("{:?}: no texture of a card's", self.desc));
        }
        let (heap, place) = self.card.take(kind, info.SizeInBytes, &self.me)?;
        let mut made: Option<ID3D12Resource> = None;
        let casts = (!self.casts.is_empty()).then_some(&self.casts[..]);
        // SAFETY: a stretch of a heap of ours that nobody else has; the description and the list live for the call.
        let created = unsafe { device.CreatePlacedResource2(&heap, place.at, &desc, D3D12_BARRIER_LAYOUT_COMMON, None, casts, &mut made) };
        match (created, made) {
            (Ok(()), Some(resource)) => Ok(Made { card: self.card.clone(), resource, place }),
            (created, _) => {
                self.card.give(place);
                Err(format!("{:?}: {created:?}", self.desc))
            }
        }
    }

    /// The number the card has for a level (the file's) of a slice.
    fn part(&self, level: u32, slice: u32) -> Option<u32> {
        let own = level.checked_sub(self.base).filter(|&l| l < self.levels)?;
        let slices = if self.desc.Dimension == D3D12_RESOURCE_DIMENSION_TEXTURE3D { 1 } else { u32::from(self.desc.DepthOrArraySize) };
        (slice < slices).then_some(own + slice * self.levels)
    }

    /// A view's words (`None`: of all there is) with the levels as this texture has them. `None`: the card has no such view of it.
    pub(super) fn view(&self, words: Option<&[u32; 10]>) -> Option<[u32; 10]> {
        let (dimension, depth) = (self.desc.Dimension, u32::from(self.desc.DepthOrArraySize));
        let volume = dimension == D3D12_RESOURCE_DIMENSION_TEXTURE3D;
        let own = self.desc.Format.0 as u32;
        let mut w = words.copied().unwrap_or_else(|| {
            let mut w = [0u32; 10];
            (w[2], w[5]) = (D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING, u32::MAX);
            w[1] = match dimension {
                D3D12_RESOURCE_DIMENSION_TEXTURE1D => 2,
                D3D12_RESOURCE_DIMENSION_TEXTURE3D => 8,
                _ => 4,
            };
            if depth > 1 && !volume {
                (w[1], w[7]) = (w[1] + 1, depth);
            }
            w
        });
        // (A view with other dimensions than the texture's takes the card down.)
        let clamp = match (dimension, w[1]) {
            (D3D12_RESOURCE_DIMENSION_TEXTURE1D, 2) | (D3D12_RESOURCE_DIMENSION_TEXTURE3D, 8) => 6,
            (D3D12_RESOURCE_DIMENSION_TEXTURE1D, 3) => 8,
            (D3D12_RESOURCE_DIMENSION_TEXTURE2D, 4) => 7,
            (D3D12_RESOURCE_DIMENSION_TEXTURE2D, 5) => 9,
            (D3D12_RESOURCE_DIMENSION_TEXTURE2D, 9) if depth >= 6 => 6,
            (D3D12_RESOURCE_DIMENSION_TEXTURE2D, 10) if depth >= 6 => 8,
            _ => return None,
        };
        let asked = match pc_format(w[0]) {
            0 => own,
            f => f,
        };
        w[0] = (!typeless(asked) && family(asked) == family(own)).then_some(asked)?;
        let (first, count) = (w[4], w[5]);
        let begin = first.max(self.held).saturating_sub(self.base).min(self.levels - 1);
        if count != u32::MAX {
            w[5] = first.saturating_add(count).saturating_sub(self.base).saturating_sub(begin).clamp(1, self.levels - begin);
        }
        w[4] = begin;
        w[clamp] = (f32::from_bits(w[clamp]) - self.base as f32).max(0.0).to_bits();
        decode::part(&w, false, self.levels, depth, volume)?;
        Some(w)
    }
}

/// A buffer rows are laid out in: ordinary memory the card can read.
struct Chunk {
    resource: ID3D12Resource,
    cpu: usize,
    bytes: u64,
}

#[derive(Default)]
struct Room {
    /// (Whoever has rows in one holds it: one only this list holds is free.)
    all: Vec<Arc<Chunk>>,
    /// The one rows are laid out in just now, and how much of it is taken.
    now: Option<(Arc<Chunk>, u64)>,
    used: Option<Instant>,
}

/// Rows for some levels and slices of a texture, kept until the card has copied them.
pub(super) struct Upload {
    chunk: Arc<Chunk>,
    parts: Vec<(u32, D3D12_PLACED_SUBRESOURCE_FOOTPRINT)>,
    bytes: u64,
}

/// A texture to be filled, for a handle that shows it when it is.
pub(super) struct Job {
    pub(super) handle: u64,
    pub(super) into: Arc<Tex>,
    pub(super) uploads: Vec<Upload>,
    /// Levels it has in common with an older one: that, and the parts (its, ours).
    pub(super) kept: Option<(Arc<Tex>, Vec<(u32, u32)>)>,
    /// When its first bytes were there.
    pub(super) since: Instant,
}

struct Event(HANDLE);
// SAFETY: an event's handle, which any thread may use.
unsafe impl Send for Event {}
// SAFETY: as above.
unsafe impl Sync for Event {}

impl Event {
    fn new() -> Result<Event, String> {
        // SAFETY: a plain creation.
        unsafe { CreateEventW(None, false, false, None) }.map(Event).map_err(err("an event"))
    }
}

#[derive(Default)]
pub(super) struct Counts {
    made: AtomicU64,
    /// Microseconds.
    making: AtomicU64,
    failed: AtomicU32,
    /// Textures that waited for a later frame at the most at a time.
    held: AtomicU64,
    alive: AtomicU64,
    alive_bytes: AtomicU64,
    lists: AtomicU64,
    uploaded: AtomicU64,
    parts: AtomicU64,
    parts_kept: AtomicU64,
    /// Times somebody had to wait for room to lay rows out in.
    waits: AtomicU64,
    /// Heaps made before somebody wanted one, and when somebody did.
    ahead: AtomicU64,
    at_once: AtomicU64,
    read_back: AtomicU64,
    /// Textures that moved, their bytes, and heaps that were to become empty: did, did not.
    moved: AtomicU64,
    moved_bytes: AtomicU64,
    emptied: AtomicU64,
    stubborn: AtomicU64,
}

/// See the module.
pub(super) struct Card {
    device: ID3D12Device10,
    queue: ID3D12CommandQueue,
    /// The queue's kind, and its lists'.
    kind: D3D12_COMMAND_LIST_TYPE,
    fence: ID3D12Fence,
    /// The fence's last value. (Held while a list is sent: the values go up in the lists' order.)
    sent: Mutex<u64>,
    /// Textures in blocks may begin with a level that ends within one.
    broken_blocks: bool,
    heaps: Mutex<[Vec<Option<Heap>>; 2]>,
    /// Heaps nothing was ever put in, or nothing is any more; somebody took one.
    spares: Mutex<[Vec<ID3D12Heap>; 2]>,
    wants_spares: Condvar,
    graves: Mutex<Vec<(ID3D12Resource, Place)>>,
    /// Bytes and alignment of each shape of texture there was ([`Card::size`]).
    sizes: RwLock<HashMap<[u64; 6], (u64, u64)>>,
    /// Textures that are to lie elsewhere.
    moves: Mutex<VecDeque<Weak<Tex>>>,
    /// Windows lets us have little more than we have.
    short: AtomicBool,
    room: Mutex<Room>,
    jobs: Mutex<VecDeque<Job>>,
    /// How many frames began.
    frames: AtomicU64,
    /// Handles somebody waits for ([`Card::hurry`]).
    hurried: Mutex<Vec<u64>>,
    /// Set when there is something to do; set when the card has come so far.
    woken: [Event; 2],
    adapter: Option<IDXGIAdapter3>,
    failures: Mutex<Vec<String>>,
    pub(super) counts: Counts,
}

impl Drop for Card {
    fn drop(&mut self) {
        let sent = *lock(&self.sent);
        if sent > 0 {
            // SAFETY: our fence; without an event the call returns when it has come so far.
            let _ = unsafe { self.fence.SetEventOnCompletion(sent, HANDLE::default()) };
        }
    }
}

impl Card {
    /// What the card needs for such a texture. It is asked once for each shape there is: 40 textures are made a frame, and each question took it 25 us.
    fn size(&self, d: &D3D12_RESOURCE_DESC1) -> D3D12_RESOURCE_ALLOCATION_INFO {
        let key = [
            (d.Dimension.0 as u64) << 32 | d.Format.0 as u32 as u64,
            d.Alignment,
            d.Width,
            u64::from(d.Height) << 32 | u64::from(d.DepthOrArraySize) << 16 | u64::from(d.MipLevels),
            u64::from(d.SampleDesc.Count) << 32 | u64::from(d.SampleDesc.Quality),
            (d.Layout.0 as u64) << 32 | d.Flags.0 as u32 as u64,
        ];
        if let Some(&(bytes, alignment)) = self.sizes.read().unwrap_or_else(|e| e.into_inner()).get(&key) {
            return D3D12_RESOURCE_ALLOCATION_INFO { SizeInBytes: bytes, Alignment: alignment };
        }
        // SAFETY: a plain query.
        let info = unsafe { self.device.GetResourceAllocationInfo2(0, 1, d, None) };
        self.sizes.write().unwrap_or_else(|e| e.into_inner()).insert(key, (info.SizeInBytes, info.Alignment));
        info
    }

    pub(super) fn new(device: &ID3D12Device) -> Result<Arc<Card>, String> {
        // SAFETY: plain creations and queries.
        unsafe {
            let kind = super::mapper::kind("LARP_PC_FILES_QUEUE");
            let desc = D3D12_COMMAND_QUEUE_DESC { Type: kind, ..Default::default() };
            let queue: ID3D12CommandQueue = device.CreateCommandQueue(&desc).map_err(err("the files' queue"))?;
            let mut o = D3D12_FEATURE_DATA_D3D12_OPTIONS8::default();
            let asked = device.CheckFeatureSupport(D3D12_FEATURE_D3D12_OPTIONS8, (&raw mut o).cast(), size_of_val(&o) as u32);
            let adapter = CreateDXGIFactory2::<IDXGIFactory4>(DXGI_CREATE_FACTORY_FLAGS(0)).and_then(|f| f.EnumAdapterByLuid(device.GetAdapterLuid())).ok();
            hold(device);
            Ok(Arc::new(Card {
                queue,
                fence: device.CreateFence(0, D3D12_FENCE_FLAG_NONE).map_err(err("the files' fence"))?,
                sent: Mutex::new(0),
                broken_blocks: asked.is_ok() && o.UnalignedBlockTexturesSupported.as_bool(),
                heaps: Mutex::default(),
                spares: Mutex::default(),
                wants_spares: Condvar::new(),
                graves: Mutex::default(),
                sizes: RwLock::default(),
                moves: Mutex::default(),
                short: AtomicBool::new(false),
                room: Mutex::default(),
                jobs: Mutex::default(),
                frames: AtomicU64::new(0),
                hurried: Mutex::default(),
                woken: [Event::new()?, Event::new()?],
                adapter,
                failures: Mutex::default(),
                counts: Counts::default(),
                kind,
                device: device.cast().map_err(err("the device is no ID3D12Device10"))?,
            }))
        }
    }

    /// Counts what the card would not do, and says the first few.
    fn failed(&self, why: &str) {
        self.counts.failed.fetch_add(1, Relaxed);
        let mut all = lock(&self.failures);
        if all.len() < 12 && !all.iter().any(|w| w == why) {
            tracing::warn!(why, "PC renderer: a file's texture");
            all.push(why.to_owned());
        }
    }

    /// A stretch of a heap of this kind for a texture, and the heap.
    fn take(&self, kind: usize, bytes: u64, of: &Weak<Tex>) -> Result<(ID3D12Heap, Place), String> {
        let bytes = bytes.max(1).next_multiple_of(STEP[kind]);
        loop {
            for (n, h) in lock(&self.heaps)[kind].iter_mut().enumerate() {
                if let Some(h) = h
                    && h.closing.is_none()
                    && let Some(at) = h.stretches.take(bytes)
                {
                    h.empty = None;
                    h.used += bytes;
                    h.of.insert(at, of.clone());
                    return Ok((h.heap.clone(), Place { kind, heap: n, at, bytes }));
                }
            }
            // (Without the lock: Windows takes milliseconds over one, and others find room meanwhile.)
            let size = HEAP[kind].max(bytes);
            let spare = if size == HEAP[kind] { lock(&self.spares)[kind].pop() } else { None };
            self.wants_spares.notify_one();
            let heap = match spare {
                Some(heap) => heap,
                None => {
                    self.counts.at_once.fetch_add(1, Relaxed);
                    let began = Instant::now();
                    let heap = self.heap(size);
                    slow::spent(On::Room, began.elapsed());
                    heap?
                }
            };
            let new = Some(Heap { heap, bytes: size, used: 0, stretches: Stretches::of(size), of: BTreeMap::new(), empty: Some(Instant::now()), closing: None, rests: None });
            let mut heaps = lock(&self.heaps);
            match heaps[kind].iter().position(Option::is_none) {
                Some(n) => heaps[kind][n] = new,
                None => heaps[kind].push(new),
            }
        }
    }

    fn heap(&self, size: u64) -> Result<ID3D12Heap, String> {
        let desc = D3D12_HEAP_DESC {
            SizeInBytes: size,
            Properties: D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() },
            Flags: D3D12_HEAP_FLAG_ALLOW_ONLY_NON_RT_DS_TEXTURES | D3D12_HEAP_FLAG_CREATE_NOT_ZEROED,
            ..Default::default()
        };
        let mut heap: Option<ID3D12Heap> = None;
        let began = Instant::now();
        // SAFETY: a plain creation.
        unsafe { self.device.CreateHeap(&desc, &mut heap) }.map_err(err("a heap for textures"))?;
        slow::span(began, "a heap for textures", || format!(" of {} KB", size >> 10));
        let heap = heap.ok_or("no heap for textures")?;
        super::card::goes_first(&self.device, &heap);
        Ok(heap)
    }

    /// Makes heaps before somebody wants them, until the process ends: Windows and the driver make one at a time, 32 MiB in about 6 ms, and whoever
    /// needs a texture would wait for that.
    pub(super) fn work_ahead(&self) {
        loop {
            let wanting = {
                let mut spares = lock(&self.spares);
                loop {
                    let short = self.short.load(Relaxed);
                    let wanting = (0..2).rev().find(|&k| spares[k].len() < spares_wanted(k, short));
                    if wanting.is_some() {
                        break wanting;
                    }
                    if short && (0..2).any(|k| spares[k].len() > spares_wanted(k, short)) || short && spares_wanted(0, short) == 0 {
                        break None;
                    }
                    spares = self.wants_spares.wait(spares).unwrap_or_else(|e| e.into_inner());
                }
            };
            let made = wanting.map(|k| (k, self.heap(HEAP[k])));
            match made {
                Some((k, Ok(heap))) => {
                    self.counts.ahead.fetch_add(1, Relaxed);
                    lock(&self.spares)[k].push(heap);
                }
                // (Short of memory, or the card would not: later.)
                _ => {
                    let gone: Vec<_> = {
                        let mut spares = lock(&self.spares);
                        let short = self.short.load(Relaxed);
                        let refused = wanting.is_some();
                        let mut gone = Vec::new();
                        for k in 0..2 {
                            let keep = if refused { 0 } else { spares_wanted(k, short).min(spares[k].len()) };
                            gone.extend(spares[k].split_off(keep));
                        }
                        gone
                    };
                    drop(gone);
                    std::thread::sleep(Duration::from_secs(1));
                }
            }
        }
    }

    fn give(&self, p: Place) {
        let mut heaps = lock(&self.heaps);
        if let Some(Some(h)) = heaps[p.kind].get_mut(p.heap) {
            h.stretches.give(p.at, p.bytes);
            h.of.remove(&p.at);
            h.used -= p.bytes;
            if h.used == 0 {
                h.empty = Some(Instant::now());
            }
        }
    }

    /// Chooses the emptiest heap of either kind to become empty, if much of the heaps is free and the others have room for what is in it. Then all of
    /// its textures are to move.
    fn choose(&self) {
        let short = self.short.load(Relaxed);
        let mut moves = Vec::new();
        for (kind, heaps) in lock(&self.heaps).iter_mut().enumerate() {
            let (mut all, mut free, mut closing) = (0, 0, 0);
            for h in heaps.iter_mut().flatten() {
                if h.closing.is_some_and(|c| c.elapsed() >= STUBBORN) {
                    (h.closing, h.rests) = (None, Some(Instant::now()));
                    self.counts.stubborn.fetch_add(1, Relaxed);
                }
                all += h.bytes;
                free += h.bytes - h.used;
                closing += usize::from(h.closing.is_some());
            }
            if closing >= if short { 3 } else { 1 } || free < (2 * HEAP[kind]).max(all / if short { 16 } else { 8 }) {
                continue;
            }
            // (Some is lost where the others have it in short stretches.)
            let fits = |h: &Heap| h.used <= h.bytes / 4 * 3 && h.used + h.used / 4 <= free - (h.bytes - h.used);
            let rested = |h: &Heap| h.rests.is_none_or(|r| r.elapsed() >= REST);
            let open = |h: &Heap| h.closing.is_none();
            let mut some: Vec<(u64, usize)> =
                (heaps.iter().enumerate()).filter_map(|(n, h)| h.as_ref().filter(|h| open(h) && h.used > 0 && fits(h) && rested(h)).map(|h| (h.used, n))).collect();
            some.sort_unstable();
            let chosen = some.into_iter().map(|(_, n)| n).find(|&n| {
                let others = heaps.iter().enumerate().filter(|&(o, _)| o != n).filter_map(|(_, h)| h.as_ref().filter(|h| open(h)).map(|h| h.stretches.clone()));
                heaps[n].as_ref().is_some_and(|h| all_fit(&h.taken(), others.collect()))
            });
            if let Some(h) = chosen.and_then(|n| heaps[n].as_mut()) {
                h.closing = Some(Instant::now());
                moves.extend(h.of.values().cloned());
            }
        }
        lock(&self.moves).extend(moves);
    }

    /// Some of the textures that are to move.
    fn next_moves(&self) -> Vec<Arc<Tex>> {
        let (most, mut bytes) = MOVES[usize::from(self.short.load(Relaxed))];
        let mut moves = lock(&self.moves);
        let mut some = Vec::new();
        while some.len() < most
            && bytes > 0
            && let Some(t) = moves.pop_front()
        {
            if let Some(t) = t.upgrade() {
                bytes = bytes.saturating_sub(t.bytes());
                some.push(t);
            }
        }
        some
    }

    /// Bytes of the heaps, and how many of them nobody has.
    pub(super) fn memory(&self) -> (u64, u64) {
        let heaps = lock(&self.heaps);
        heaps.iter().flatten().flatten().fold((0, 0), |(all, free), h| (all + h.bytes, free + h.bytes - h.used))
    }

    /// What Windows lets us have of the card's memory, and what we have.
    pub(super) fn budget(&self) -> Option<(u64, u64)> {
        let mut info = DXGI_QUERY_VIDEO_MEMORY_INFO::default();
        // SAFETY: a plain query into our own structure.
        unsafe { self.adapter.as_ref()?.QueryVideoMemoryInfo(0, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, &mut info) }.ok()?;
        self.short.store(info.CurrentUsage + SHORT > info.Budget, Relaxed);
        Some((info.Budget, info.CurrentUsage))
    }

    fn chunk(&self, bytes: u64) -> Result<Arc<Chunk>, String> {
        // (Ordinary memory in the processor's caches: rows are laid out in no order the other kinds would like.)
        let props = D3D12_HEAP_PROPERTIES {
            Type: D3D12_HEAP_TYPE_CUSTOM,
            CPUPageProperty: D3D12_CPU_PAGE_PROPERTY_WRITE_BACK,
            MemoryPoolPreference: D3D12_MEMORY_POOL_L0,
            ..Default::default()
        };
        let mut made: Option<ID3D12Resource> = None;
        let mut cpu = std::ptr::null_mut();
        // SAFETY: a plain creation, mapped for as long as it lives.
        unsafe {
            let began = Instant::now();
            let desc = buffer_desc(bytes, D3D12_RESOURCE_FLAG_NONE);
            self.device.CreateCommittedResource(&props, D3D12_HEAP_FLAG_CREATE_NOT_ZEROED, &desc, D3D12_RESOURCE_STATE_COMMON, None, &mut made).map_err(err("room for rows"))?;
            slow::span(began, "room for rows", || format!(" {} KB", bytes >> 10));
            let resource = made.ok_or("no room for rows")?;
            resource.Map(0, None, Some(&mut cpu)).map_err(err("its mapping"))?;
            Ok(Arc::new(Chunk { resource, cpu: cpu as usize, bytes }))
        }
    }

    /// Room for rows: a buffer and where in it. `patient`: if there is none, it is waited for until the card has done some of its work. (Not by
    /// whoever has something the worker needs for that.)
    fn room(&self, bytes: u64, patient: bool) -> Result<(Arc<Chunk>, u64), String> {
        if bytes > CHUNK / 2 {
            return Ok((self.chunk(bytes)?, 0));
        }
        let mut waited = false;
        loop {
            {
                let mut room = lock(&self.room);
                room.used = Some(Instant::now());
                if let Some((chunk, taken)) = &mut room.now {
                    let at = taken.next_multiple_of(PLACEMENT);
                    if at + bytes <= chunk.bytes {
                        *taken = at + bytes;
                        return Ok((chunk.clone(), at));
                    }
                }
                room.now = None;
                let free = room.all.iter().find(|c| Arc::strong_count(c) == 1).cloned();
                // (Only for the card, and only while it has something to do.)
                let next = match free {
                    Some(c) => Some(c),
                    None if room.all.len() < CHUNKS || !patient || !self.busy() => {
                        let c = self.chunk(CHUNK)?;
                        room.all.push(c.clone());
                        Some(c)
                    }
                    None => None,
                };
                if let Some(c) = next {
                    room.now = Some((c.clone(), bytes));
                    return Ok((c, 0));
                }
            }
            if !waited {
                self.counts.waits.fetch_add(1, Relaxed);
                waited = true;
            }
            std::thread::sleep(Duration::from_micros(300));
        }
    }

    /// Whether the card, or the worker, has something of ours to do.
    fn busy(&self) -> bool {
        // SAFETY: a plain query.
        !lock(&self.jobs).is_empty() || unsafe { self.fence.GetCompletedValue() } < *lock(&self.sent)
    }

    /// Lays pieces (level, slice) of a read out for `to`. Also which of them could be.
    ///
    /// The texture is made here, too: several threads lay out, and the one that sends to the card has a thousand at once when much is loaded.
    pub(super) fn lay(&self, to: &Tex, read: &Read<'_>, pieces: &[(u32, u32)]) -> Option<(Upload, Vec<(u32, u32)>)> {
        if early() {
            to.there();
        }
        let mut bytes = 0u64;
        let rows: Vec<(u64, Rows)> = pieces
            .iter()
            .map(|&(level, _)| {
                let r = Rows::of(read.image, level - read.shift, PITCH);
                let at = bytes.next_multiple_of(PLACEMENT);
                bytes = at + r.bytes();
                (at, r)
            })
            .collect();
        let (chunk, at) = self.room(bytes, true).map_err(|why| self.failed(&why)).ok()?;
        // SAFETY: a stretch of a mapped buffer that is this call's alone.
        let memory = unsafe { std::slice::from_raw_parts_mut((chunk.cpu + at as usize) as *mut u8, bytes as usize) };
        let laid = read.lay(pieces, &rows, memory);
        let (mut parts, mut done) = (Vec::with_capacity(pieces.len()), Vec::with_capacity(pieces.len()));
        for ((&(level, slice), (from, r)), ok) in pieces.iter().zip(&rows).zip(laid) {
            if ok && let Some(part) = to.part(level, slice) {
                parts.push((part, r.footprint(to.desc.Format, at + from)));
                done.push((level, slice));
            }
        }
        Some((Upload { chunk, parts, bytes }, done))
    }

    /// Rows of nothing, for pieces whose bytes never came.
    pub(super) fn blank(&self, to: &Tex, layout: &Layout, pieces: &[(u32, u32)]) -> Option<Upload> {
        let most = pieces.iter().map(|&(level, _)| Rows::of(layout, level, PITCH).bytes()).max()?;
        let (chunk, at) = self.room(most, false).map_err(|why| self.failed(&why)).ok()?;
        // SAFETY: as in `lay`.
        unsafe { std::ptr::write_bytes((chunk.cpu + at as usize) as *mut u8, 0, most as usize) };
        let part = |&(level, slice): &(u32, u32)| Some((to.part(level, slice)?, Rows::of(layout, level, PITCH).footprint(to.desc.Format, at)));
        Some(Upload { chunk, parts: pieces.iter().filter_map(part).collect(), bytes: most })
    }

    /// The parts of two textures of one file that hold the same level of the same slice.
    pub(super) fn common(old: &Tex, new: &Tex, level: u32, slice: u32) -> Option<(u32, u32)> {
        (level >= old.held).then(|| Some((old.part(level, slice)?, new.part(level, slice)?))).flatten()
    }

    /// Asks for a texture to be filled. Those of one handle are done in the order they were asked for.
    pub(super) fn send(&self, job: Job) {
        let first = {
            let mut jobs = lock(&self.jobs);
            jobs.push_back(job);
            jobs.len() == 1
        };
        // (Behind others the worker finds it by itself: it stops looking only when it saw none, or when enough lists are on their way, and looks
        // again when one of those is through. But some that wait for the next frame's bytes may be all that is there.)
        if !first && finer_a_frame() > MANY {
            return;
        }
        // SAFETY: our event.
        let _ = unsafe { SetEvent(self.woken[0].0) };
    }

    /// Jobs for one list, those `pace` lets go.
    fn next(&self, pace: &mut Pace) -> Vec<Job> {
        let mut jobs = lock(&self.jobs);
        if jobs.is_empty() {
            return Vec::new();
        }
        pace.turn(self.frames.load(Relaxed), Instant::now());
        pace.hurried.clone_from(&lock(&self.hurried));
        (pace.fresh, pace.list) = (new_a_frame(), at_once());
        let bytes = |j: &Job| j.uploads.iter().map(|u| u.bytes).sum::<u64>();
        static FIRST: super::live::Live = super::live::Live::new("LARP_PC_WAITED_FIRST");
        if !pace.hurried.is_empty() && FIRST.get() != Some(0) {
            let of = |t: &Arc<Tex>| Arc::as_ptr(t) as usize;
            let all: Vec<_> = jobs.iter().map(|j| (j.handle, of(&j.into), j.kept.as_ref().map(|(old, _)| of(old)))).collect();
            let goes = ahead(&all, &pace.hurried);
            if goes.contains(&true) {
                // (A list of their own: it is short.)
                let (mut n, mut sum) = (0, 0);
                let (go, wait): (Vec<_>, Vec<_>) = jobs.drain(..).zip(goes).partition(|(j, goes)| {
                    let now = *goes && n < TEXTURES_AT_ONCE && sum < at_once();
                    if *goes {
                        // (Once one has to stay all behind it do: some may build on it.)
                        (n, sum) = if now { (n + 1, sum + bytes(j)) } else { (TEXTURES_AT_ONCE, sum) };
                    }
                    now
                });
                jobs.extend(wait.into_iter().map(|(j, _)| j));
                return go.into_iter().map(|(j, _)| j).collect();
            }
        }
        let waiting = jobs.iter().filter(|j| j.kept.is_some()).map(bytes).sum::<u64>();
        let goes = pace.picks(finer_a_frame().max(waiting / BEHIND), jobs.iter().map(|j| (j.handle, j.kept.is_some(), bytes(j))));
        let (go, wait): (Vec<_>, Vec<_>) = jobs.drain(..).zip(goes).partition(|(_, goes)| *goes);
        jobs.extend(wait.into_iter().map(|(j, _)| j));
        self.counts.held.fetch_max(jobs.len() as u64, Relaxed);
        go.into_iter().map(|(j, _)| j).collect()
    }

    /// A frame begins: it has bytes for finer levels again, and whatever waits for them goes.
    pub(super) fn begins(&self) {
        self.frames.fetch_add(1, Relaxed);
        if !lock(&self.jobs).is_empty() {
            // SAFETY: our event.
            let _ = unsafe { SetEvent(self.woken[0].0) };
        }
    }

    /// Somebody waits for what a handle is to show: until what this gives back goes, nothing of the handle's is held for a later frame, which may begin
    /// only once the wait is over.
    pub(super) fn hurry(&self, handle: u64) -> Hurry<'_> {
        lock(&self.hurried).push(handle);
        // SAFETY: our event.
        let _ = unsafe { SetEvent(self.woken[0].0) };
        Hurry(self, handle)
    }

    /// Sends a closed list, and says which value the fence has when it is done.
    fn execute(&self, list: &ID3D12GraphicsCommandList7) -> Result<u64, String> {
        let list: ID3D12CommandList = list.cast().map_err(err("a list"))?;
        let mut sent = lock(&self.sent);
        // SAFETY: a closed list of our own; whoever sends it keeps what it names until the fence has come so far.
        unsafe {
            let began = Instant::now();
            self.queue.ExecuteCommandLists(&[Some(list)]);
            slow::span(began, "hands over copies", String::new);
            self.queue.Signal(&self.fence, *sent + 1).map_err(err("the files' signal"))?;
        }
        *sent += 1;
        self.counts.lists.fetch_add(1, Relaxed);
        Ok(*sent)
    }

    fn list(&self) -> Result<(ID3D12CommandAllocator, ID3D12GraphicsCommandList7), String> {
        // SAFETY: plain creations.
        unsafe {
            let a: ID3D12CommandAllocator = self.device.CreateCommandAllocator(self.kind).map_err(err("the files' allocator"))?;
            let l: ID3D12GraphicsCommandList7 = self.device.CreateCommandList(0, self.kind, &a, None).map_err(err("the files' list"))?;
            Ok((a, l))
        }
    }

    /// The rows of a level (the file's) as the card has them, slice after slice without gaps. Waits for the card.
    pub(super) fn read(&self, from: &Tex, layout: &Layout, level: u32) -> Option<Vec<u8>> {
        let read = || -> Result<Vec<u8>, String> {
            let made = from.there().ok_or("no texture")?;
            let texture = &made.resource;
            let r = Rows::of(layout, level, PITCH);
            let step = r.bytes().next_multiple_of(PLACEMENT);
            let slices = tiles::slices(layout);
            let props = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_READBACK, ..Default::default() };
            let desc = buffer_desc(step * u64::from(slices), D3D12_RESOURCE_FLAG_NONE);
            let mut to: Option<ID3D12Resource> = None;
            // SAFETY: a buffer with room for every slice's rows, read when the list that fills it has run.
            unsafe {
                self.device.CreateCommittedResource(&props, D3D12_HEAP_FLAG_NONE, &desc, D3D12_RESOURCE_STATE_COPY_DEST, None, &mut to).map_err(err("a buffer to read"))?;
                let to = to.ok_or("no buffer to read")?;
                let (_allocator, list) = self.list()?;
                for slice in 0..slices {
                    let part = from.part(level, slice).ok_or("a level it does not have")?;
                    let rows = r.footprint(from.desc.Format, step * u64::from(slice));
                    list.CopyTextureRegion(&of_rows(&to, rows), 0, 0, 0, &of_part(texture, part), None);
                }
                list.Close().map_err(err("a list that reads"))?;
                let value = self.execute(&list)?;
                self.fence.SetEventOnCompletion(value, HANDLE::default()).map_err(err("the wait for a read"))?;
                let mut p = std::ptr::null_mut();
                to.Map(0, None, Some(&mut p)).map_err(err("the mapping of a read"))?;
                let mut all = Vec::with_capacity((u64::from(r.row) * u64::from(r.rows * r.depth * slices)) as usize);
                for slice in 0..slices as usize {
                    for row in 0..(r.rows * r.depth) as usize {
                        all.extend_from_slice(std::slice::from_raw_parts(p.cast::<u8>().add(slice * step as usize + row * r.pitch as usize), r.row as usize));
                    }
                }
                self.counts.read_back.fetch_add(1, Relaxed);
                Ok(all)
            }
        };
        read().map_err(|why| self.failed(&format!("read back: {why}"))).ok()
    }

    pub(super) fn line(&self) -> String {
        let c = &self.counts;
        let n = |v: &AtomicU64| v.load(Relaxed);
        let (all, free) = self.memory();
        let (heaps, small) = {
            let h = lock(&self.heaps);
            (h[1].iter().flatten().count(), h[0].iter().flatten().count())
        };
        let room = lock(&self.room).all.len();
        format!(
            "{} textures there with {} MiB in {heaps} heaps and {small} small ones ({} MiB, {} free); {} made in {:.0} ms ({} failed); {} lists copied {} MiB in {} parts and {} \
             from older textures; {room} buffers for rows, {} waits for room; {} heaps made ahead, {} when somebody waited; {} read back; {} moved with {} MiB, {} heaps emptied so, {} not",
            n(&c.alive),
            n(&c.alive_bytes) >> 20,
            all >> 20,
            free >> 20,
            n(&c.made),
            n(&c.making) as f64 / 1000.0,
            c.failed.load(Relaxed),
            n(&c.lists),
            n(&c.uploaded) >> 20,
            n(&c.parts),
            n(&c.parts_kept),
            n(&c.waits),
            n(&c.ahead),
            n(&c.at_once),
            n(&c.read_back),
            n(&c.moved),
            n(&c.moved_bytes) >> 20,
            n(&c.emptied),
            n(&c.stubborn),
        )
    }
}

fn of_part(texture: &ID3D12Resource, part: u32) -> D3D12_TEXTURE_COPY_LOCATION {
    location(texture, D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX, D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: part })
}
fn of_rows(buffer: &ID3D12Resource, rows: D3D12_PLACED_SUBRESOURCE_FOOTPRINT) -> D3D12_TEXTURE_COPY_LOCATION {
    location(buffer, D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT, D3D12_TEXTURE_COPY_LOCATION_0 { PlacedFootprint: rows })
}
fn location(resource: &ID3D12Resource, kind: D3D12_TEXTURE_COPY_TYPE, what: D3D12_TEXTURE_COPY_LOCATION_0) -> D3D12_TEXTURE_COPY_LOCATION {
    // SAFETY: the interface's own pointer, borrowed for a call during which the caller's lives.
    let borrowed = unsafe { std::mem::transmute::<usize, ManuallyDrop<Option<ID3D12Resource>>>(resource.as_raw() as usize) };
    D3D12_TEXTURE_COPY_LOCATION { pResource: borrowed, Type: kind, Anonymous: what }
}

/// What the card is through with.
pub(super) enum Done {
    Filled(Job),
    /// The texture lies elsewhere now: whoever shows it shows that.
    Moved(Arc<Tex>),
}

/// A texture on its way to another place. `copied`: with what is in it; else it has been there since the list was made.
struct Move {
    tex: Arc<Tex>,
    to: Arc<Made>,
    copied: bool,
}

/// `LARP_PC_MOVE_UNFILLED=1`: textures the card has not filled yet are copied when they move, as before.
fn copies_all() -> bool {
    static AS_BEFORE: LazyLock<bool> = LazyLock::new(|| std::env::var("LARP_PC_MOVE_UNFILLED").is_ok_and(|v| v.trim() == "1"));
    *AS_BEFORE
}

/// A list on its way: the fence's value when it is done, what it does, what it was recorded with, and all it names.
struct Flight {
    value: u64,
    jobs: Vec<Job>,
    moves: Vec<Move>,
    recorded: Recorded,
    _held: Vec<Arc<Made>>,
}

type Recorded = (ID3D12CommandAllocator, ID3D12GraphicsCommandList7);

/// Records the copies of some jobs; `held`: what lists that name it need to live.
fn fill(card: &Card, list: &ID3D12GraphicsCommandList7, jobs: &[Job], held: &mut Vec<Arc<Made>>) {
    let c = &card.counts;
    for job in jobs {
        let Some(into) = job.into.there() else { continue };
        if job.kept.is_some() || !job.uploads.is_empty() {
            job.into.filled.store(true, Relaxed);
        }
        // SAFETY: the list names textures and buffers the jobs and `held` hold, which are kept until it has run.
        unsafe {
            if let Some((old, parts)) = &job.kept
                && let Some(old) = old.there()
            {
                // (The older one may have been filled a moment ago, in this list.)
                let b = [D3D12_GLOBAL_BARRIER {
                    SyncBefore: D3D12_BARRIER_SYNC_COPY,
                    SyncAfter: D3D12_BARRIER_SYNC_COPY,
                    AccessBefore: D3D12_BARRIER_ACCESS_COPY_DEST,
                    AccessAfter: D3D12_BARRIER_ACCESS_COPY_SOURCE,
                }];
                list.Barrier(&[D3D12_BARRIER_GROUP {
                    Type: D3D12_BARRIER_TYPE_GLOBAL,
                    NumBarriers: 1,
                    Anonymous: D3D12_BARRIER_GROUP_0 { pGlobalBarriers: b.as_ptr() },
                }]);
                for &(from, to) in parts {
                    list.CopyTextureRegion(&of_part(&into.resource, to), 0, 0, 0, &of_part(&old.resource, from), None);
                }
                c.parts_kept.fetch_add(parts.len() as u64, Relaxed);
                held.push(old);
            }
            for u in &job.uploads {
                for (part, rows) in &u.parts {
                    list.CopyTextureRegion(&of_part(&into.resource, *part), 0, 0, 0, &of_rows(&u.chunk.resource, *rows), None);
                }
                c.parts.fetch_add(u.parts.len() as u64, Relaxed);
                c.uploaded.fetch_add(u.bytes, Relaxed);
            }
        }
        held.push(into);
    }
}

/// See [`Card::hurry`].
pub(super) struct Hurry<'a>(&'a Card, u64);

impl Drop for Hurry<'_> {
    fn drop(&mut self) {
        let mut all = lock(&self.0.hurried);
        if let Some(at) = all.iter().position(|&h| h == self.1) {
            all.swap_remove(at);
        }
    }
}

/// How many of a frame's bytes for finer levels are spent ([`finer_a_frame`]).
#[derive(Default)]
struct Pace {
    frame: u64,
    since: Option<Instant>,
    spent: u64,
    /// Handles nothing is held of ([`Card::hurry`]).
    hurried: Vec<u64>,
    /// Bytes a frame has for textures that show nothing yet (0: as many as come), and how many of them are spent.
    fresh: u64,
    spent_fresh: u64,
    /// Bytes of one list ([`at_once`]; 0: as many as come).
    list: u64,
}

impl Pace {
    /// Everything may be spent again once another frame began, or none did for a while.
    fn turn(&mut self, frame: u64, now: Instant) {
        if self.frame != frame || self.since.is_none_or(|t| now.duration_since(t) >= FRAME_MOST) {
            (self.frame, self.since, self.spent, self.spent_fresh) = (frame, Some(now), 0, 0);
        }
    }

    /// Which of the waiting jobs go in one list; of each its handle, whether it makes a texture finer that is shown already, and its bytes. One that
    /// shows a texture for the first time always goes. Of the finer ones as many go as the frame has bytes for, and one at least; the others wait, and
    /// with them what was asked for later for the same handles. What somebody waits for is not held ([`Card::hurry`]).
    fn picks(&mut self, most: u64, jobs: impl Iterator<Item = (u64, bool, u64)>) -> Vec<bool> {
        let (mut waiting, mut list, mut n) = (Vec::new(), 0, 0);
        jobs.map(|(handle, finer, bytes)| {
            if self.list > 0 && list >= self.list || n >= TEXTURES_AT_ONCE || waiting.contains(&handle) {
                return false;
            }
            if finer && bytes > 0 && self.spent > 0 && self.spent + bytes > most && !self.hurried.contains(&handle) {
                waiting.push(handle);
                return false;
            }
            if !finer && self.fresh > 0 && self.spent_fresh > 0 && self.spent_fresh + bytes > self.fresh && !self.hurried.contains(&handle) {
                waiting.push(handle);
                return false;
            }
            if finer { self.spent += bytes } else { self.spent_fresh += bytes }
            list += bytes;
            n += 1;
            true
        })
        .collect()
    }
}

/// The thread that sends textures to the card and says when they are there.
#[derive(Default)]
pub(super) struct Worker {
    pace: Pace,
    flights: VecDeque<Flight>,
    idle: Vec<Recorded>,
    tidied: Option<Instant>,
}

impl Worker {
    /// Sends what is to be sent, and gives `done` every job the card is through with, in their order. Whether it tidied up.
    pub(super) fn turn(&mut self, card: &Card, done: &mut dyn FnMut(Done)) -> bool {
        // (What the card is through with makes room for more. A card that is gone says it is through with everything.)
        // SAFETY: a plain query.
        self.land(card, unsafe { card.fence.GetCompletedValue() }, done);
        while self.flights.len() < flying() {
            let jobs = card.next(&mut self.pace);
            if jobs.is_empty() {
                break;
            }
            // (What cannot be sent is over as well: its handle must not wait for it.)
            let mut held = Vec::new();
            match self.record(card, |list| fill(card, list, &jobs, &mut held)) {
                Ok((value, recorded)) => self.flights.push_back(Flight { value, jobs, moves: Vec::new(), recorded, _held: held }),
                Err(why) => {
                    card.failed(&why);
                    self.land(card, u64::MAX, done);
                    jobs.into_iter().for_each(|j| done(Done::Filled(j)));
                }
            }
        }
        if self.flights.len() < 2 {
            self.moves(card);
        }
        // SAFETY: a plain query. (A card that is gone says it is through with everything.)
        let reached = unsafe { card.fence.GetCompletedValue() };
        self.land(card, reached, done);
        let began = Instant::now();
        let graves = std::mem::take(&mut *lock(&card.graves));
        let n = graves.len();
        for (resource, place) in graves {
            drop(resource);
            card.give(place);
            card.counts.alive.fetch_sub(1, Relaxed);
            card.counts.alive_bytes.fetch_sub(place.bytes, Relaxed);
        }
        slow::span(began, "gives textures back", || format!(" {n}"));
        let tidy = self.tidied.is_none_or(|t| t.elapsed() >= TIDY);
        if tidy {
            self.tidied = Some(Instant::now());
            Self::tidy(card);
        }
        tidy
    }

    /// Whether the card has nothing to do for us.
    #[cfg(test)]
    pub(super) fn idle(&self, card: &Card) -> bool {
        self.flights.is_empty() && lock(&card.jobs).is_empty() && lock(&card.moves).is_empty()
    }

    /// Sends some textures to other places.
    fn moves(&mut self, card: &Card) {
        let some = card.next_moves();
        if some.is_empty() {
            return;
        }
        // (Copies of whole textures nobody writes. What was in their places before is of no interest.)
        let (mut moves, mut held) = (Vec::with_capacity(some.len()), Vec::with_capacity(some.len()));
        for t in some {
            if let Some((old, new)) = t.there().zip(t.make()) {
                let copied = t.filled.load(Relaxed) || copies_all();
                if !copied {
                    // There is nothing to copy yet. What fills it may come before the card is through with this, and behind the copy it would be lost in
                    // the old place: so it goes to the new one from now on. (From pyrodonkey's Hustler-AMD, there from Hustler v2; GPL-3.0-or-later.)
                    *lock(&t.made) = Stand::There(new.clone());
                }
                held.push(old);
                moves.push(Move { tex: t, to: new, copied });
            }
        }
        // SAFETY: two textures of one description each; both are held until the list has run.
        let copies = |list: &ID3D12GraphicsCommandList7| held.iter().zip(&moves).filter(|(_, m)| m.copied).for_each(|(old, m)| unsafe { list.CopyResource(&m.to.resource, &old.resource) });
        match self.record(card, copies) {
            Ok((value, recorded)) => self.flights.push_back(Flight { value, jobs: Vec::new(), moves, recorded, _held: held }),
            Err(why) => {
                // (Nobody hears of the new places.)
                moves.into_iter().zip(held).filter(|(m, _)| !m.copied).for_each(|(m, old)| *lock(&m.tex.made) = Stand::There(old));
                card.failed(&why);
            }
        }
    }

    /// Everything until the fence's value `reached` is done.
    fn land(&mut self, card: &Card, reached: u64, done: &mut dyn FnMut(Done)) {
        while let Some(f) = self.flights.front() {
            if f.value > reached {
                break;
            }
            if reached == u64::MAX {
                // SAFETY: our fence; without an event the call returns when it has come so far.
                let _ = unsafe { card.fence.SetEventOnCompletion(f.value, HANDLE::default()) };
            }
            let f = self.flights.pop_front().expect("just seen");
            f.jobs.into_iter().for_each(|j| done(Done::Filled(j)));
            for Move { tex, to, copied } in f.moves {
                card.counts.moved.fetch_add(1, Relaxed);
                card.counts.moved_bytes.fetch_add(to.place.bytes, Relaxed);
                if copied {
                    *lock(&tex.made) = Stand::There(to);
                }
                done(Done::Moved(tex));
            }
            self.idle.push(f.recorded);
        }
    }

    fn record(&mut self, card: &Card, what: impl FnOnce(&ID3D12GraphicsCommandList7)) -> Result<(u64, Recorded), String> {
        // SAFETY: a list of our own whose last run is over.
        unsafe {
            let (allocator, list) = match self.idle.pop() {
                Some((a, l)) => {
                    a.Reset().map_err(err("the files' allocator again"))?;
                    l.Reset(&a, None).map_err(err("the files' list again"))?;
                    (a, l)
                }
                None => card.list()?,
            };
            let began = Instant::now();
            what(&list);
            slow::span(began, "writes copies", String::new);
            list.Close().map_err(err("the files' list"))?;
            Ok((card.execute(&list)?, (allocator, list)))
        }
    }

    /// Gives back what nobody has used for a while.
    fn tidy(card: &Card) {
        let mut gone = Vec::new();
        let short = card.short.load(Relaxed);
        for h in lock(&card.heaps).iter_mut().flatten() {
            if h.as_ref().is_some_and(|h| h.empty.is_some_and(|e| short || h.closing.is_some() || e.elapsed() >= KEPT)) {
                card.counts.emptied.fetch_add(u64::from(h.as_ref().is_some_and(|h| h.closing.is_some())), Relaxed);
                gone.extend(h.take());
            }
        }
        card.choose();
        let chunks = {
            let mut room = lock(&card.room);
            if room.used.is_some_and(|u| u.elapsed() >= KEPT) && room.all.len() > CHUNKS_KEPT {
                room.now = None;
                let (free, held): (Vec<_>, Vec<_>) = room.all.drain(..).partition(|c| Arc::strong_count(c) == 1);
                let mut free = free.into_iter();
                room.all = held;
                room.all.extend(free.by_ref().take(CHUNKS_KEPT));
                free.collect()
            } else {
                Vec::new()
            }
        };
        if short {
            // (They go, then.)
            card.wants_spares.notify_one();
        }
        // (One of the usual size is as good as a new one.)
        {
            let mut spares = lock(&card.spares);
            gone.retain(|h: &Heap| {
                let Some(k) = (0..2).find(|&k| h.bytes == HEAP[k] && spares[k].len() < spares_wanted(k, short)) else { return true };
                spares[k].push(h.heap.clone());
                false
            });
        }
        // (Outside the locks: it takes a while.)
        let (began, n, m) = (Instant::now(), gone.len(), chunks.len());
        drop((gone, chunks));
        slow::span(began, "gives heaps back", || format!(" {n} and {m}"));
    }

    /// Sleeps until there is something to do.
    pub(super) fn wait(&self, card: &Card) {
        if let Some(f) = self.flights.front() {
            // SAFETY: our fence and event.
            let _ = unsafe { card.fence.SetEventOnCompletion(f.value, card.woken[1].0) };
        }
        // SAFETY: our events.
        unsafe { WaitForMultipleObjects(&[card.woken[0].0, card.woken[1].0], false, NAP.as_millis() as u32) };
    }
}

#[cfg(test)]
mod tests {
    use super::super::files_tiles::tests::{described, painted};
    use super::super::testgpu::Gpu;
    use super::*;

    #[test]
    fn stretches_are_dealt_out_the_shortest_first_and_join_again() {
        let mut s = Stretches::of(100);
        assert_eq!((s.take(30), s.take(10), s.take(40), s.take(30)), (Some(0), Some(30), Some(40), None));
        s.give(0, 30);
        s.give(40, 40);
        // 0..30, 40..100: the shortest that is long enough.
        assert_eq!((s.longest, s.take(25), s.take(5)), (60, Some(0), Some(25)));
        s.give(30, 10);
        assert_eq!((s.longest, s.free.clone()), (70, BTreeMap::from([(30, 70)])));
        s.give(25, 5);
        s.give(0, 25);
        assert_eq!((s.longest, s.free.clone()), (100, BTreeMap::from([(0, 100)])));
        assert_eq!(s.take(100), Some(0));
        assert_eq!((s.longest, s.take(1)), (0, None));
    }

    /// For people: what it takes to make many textures at once, by parts of it and by threads.
    #[test]
    #[ignore = "a measurement"]
    fn what_making_costs() {
        let Some(gpu) = Gpu::get() else { return };
        let kinds: Vec<_> = [(512, 98), (1024, 98), (256, 71), (128, 95), (64, 98), (2048, 98), (256, 83), (512, 80)]
            .map(|(n, format): (u32, u32)| {
                let k = described(3, n, n, 1, n.ilog2() + 1, format);
                let l = tiles::layout(&k).expect("a layout");
                (k, l)
            })
            .into();
        for (threads, casts) in [(1, true), (1, false), (2, true), (3, true), (4, true), (8, true), (1, true)] {
            let card = Card::new(&gpu.device).expect("a card");
            let all: Vec<Arc<Tex>> = (0..1200)
                .map(|n| {
                    let (k, l) = &kinds[n % kinds.len()];
                    let t = Tex::new(&card, k, l, 0);
                    if !casts {
                        // SAFETY: nobody else has it yet (but a weak hand of its own).
                        unsafe { (*Arc::as_ptr(&t).cast_mut()).casts.clear() };
                    }
                    t
                })
                .collect();
            let (next, began) = (std::sync::atomic::AtomicUsize::new(0), Instant::now());
            std::thread::scope(|s| {
                for _ in 0..threads {
                    s.spawn(|| while let Some(t) = all.get(next.fetch_add(1, Relaxed)) {
                        assert!(t.there().is_some());
                    });
                }
            });
            let made = began.elapsed();
            let heaps: Vec<(u64, usize)> = (0..2).map(|k| (HEAP[k], lock(&card.heaps)[k].len())).collect();
            // The same again in the heaps there are.
            for t in &all {
                *lock(&t.made) = Stand::New;
            }
            card.device_idle_graves();
            let (next, began) = (std::sync::atomic::AtomicUsize::new(0), Instant::now());
            std::thread::scope(|s| {
                for _ in 0..threads {
                    s.spawn(|| while let Some(t) = all.get(next.fetch_add(1, Relaxed)) {
                        assert!(t.there().is_some());
                    });
                }
            });
            println!("   heaps {heaps:?}; again, in heaps that are there: {:?}", began.elapsed());
            let asked = Instant::now();
            for t in &all {
                // SAFETY: a plain query.
                std::hint::black_box(unsafe { card.device.GetResourceAllocationInfo2(0, 1, &t.desc, None) });
            }
            println!("{threads} threads, casts {casts}: 1200 in {made:?}, {:.1} us of a thread each; {:.1} us of it for one question for the size", made.as_secs_f64() * 1e6 * threads as f64 / 1200.0, asked.elapsed().as_secs_f64() * 1e6 / 1200.0);
        }
    }

    impl Card {
        /// What is in the graves gives its places back.
        fn device_idle_graves(&self) {
            for (resource, place) in std::mem::take(&mut *lock(&self.graves)) {
                drop(resource);
                self.give(place);
            }
        }
    }

    /// What a frame may spend, in these tests.
    const MOST: u64 = 48 << 20;

    /// The first levels of twenty 4096² textures in BC7: what the engine may ask for in one frame with its cap at 20.
    #[test]
    fn twenty_first_levels_leave_within_each_frames_bytes() {
        let (now, mut pace, mut sent) = (Instant::now(), Pace::default(), Vec::new());
        let mut waiting: Vec<(u64, bool, u64)> = (0..20).map(|n| (n, true, 16 << 20)).collect();
        while !waiting.is_empty() {
            pace.turn(sent.len() as u64 + 1, now);
            let goes = pace.picks(MOST, waiting.iter().copied());
            sent.push(goes.iter().filter(|&&g| g).count() * 16);
            let mut goes = goes.into_iter();
            waiting.retain(|_| goes.next() == Some(false));
            // (A second list in the same frame brings none of them.)
            assert!(!pace.picks(MOST, waiting.iter().copied()).contains(&true));
        }
        assert_eq!(sent, [48, 48, 48, 48, 48, 48, 32]);
    }

    #[test]
    fn what_shows_a_texture_first_does_not_wait_and_each_handle_keeps_its_order() {
        let mut pace = Pace::default();
        pace.turn(1, Instant::now());
        let jobs = [(1, true, 48 << 20), (3, true, 1 << 20), (4, false, 8 << 20), (3, false, 1 << 20), (5, true, 0)];
        assert_eq!(pace.picks(MOST, jobs.into_iter()), [true, false, true, false, true]);
    }

    #[test]
    fn a_frame_or_a_while_without_one_brings_new_bytes() {
        let (now, mut pace) = (Instant::now(), Pace::default());
        let mut goes = |frame, at| {
            pace.turn(frame, at);
            pace.picks(MOST, [(1, true, MOST)].into_iter()) == [true]
        };
        assert!(goes(1, now) && !goes(1, now + FRAME_MOST / 2));
        assert!(goes(2, now + FRAME_MOST / 2) && !goes(2, now + FRAME_MOST));
        assert!(goes(2, now + FRAME_MOST / 2 + FRAME_MOST));
    }

    #[test]
    fn what_somebody_waits_for_is_not_held() {
        let mut pace = Pace { spent: MOST, hurried: vec![2], ..Pace::default() };
        let jobs = [(1, true, 16 << 20), (2, true, 16 << 20), (2, true, 1 << 20), (3, true, 1 << 20)];
        assert_eq!(pace.picks(MOST, jobs.into_iter()), [false, true, true, false]);
    }

    #[test]
    fn what_somebody_waits_for_goes_first_with_what_it_builds_on() {
        // Handle, texture, the one it takes levels from.
        let jobs = [(1, 10, None), (2, 20, None), (3, 30, None), (2, 21, Some(20)), (4, 40, Some(10)), (5, 50, None)];
        assert_eq!(ahead(&jobs, &[]), [false; 6]);
        assert_eq!(ahead(&jobs, &[9]), [false; 6], "nobody of these");
        assert_eq!(ahead(&jobs, &[2]), [false, true, false, true, false, false], "both of its own");
        assert_eq!(ahead(&jobs, &[4]), [true, false, false, false, true, false], "with the one it takes levels from");
        assert_eq!(ahead(&jobs, &[3, 5]), [false, false, true, false, false, true]);
    }

    #[test]
    fn new_ones_leave_within_a_frames_bytes_only_when_asked() {
        let jobs = || [(1, false, 9 << 20), (2, false, 9 << 20), (2, true, 1 << 20)].into_iter();
        assert_eq!(Pace::default().picks(MOST, jobs()), [true, true, true]);
        let mut pace = Pace { fresh: 16 << 20, ..Pace::default() };
        assert_eq!(pace.picks(MOST, jobs()), [true, false, false]);
        // A list ends with the one that fills it, whatever a frame has.
        let mut pace = Pace { list: 16 << 20, ..Pace::default() };
        assert_eq!(pace.picks(MOST, (1..5).map(|n| (n, false, 9 << 20))), [true, true, false, false]);
    }

    #[test]
    fn a_level_larger_than_a_frames_bytes_goes_first_or_waits() {
        let (now, mut pace) = (Instant::now(), Pace::default());
        pace.turn(1, now);
        assert_eq!(pace.picks(MOST, [(1, true, 1 << 20), (2, true, 85 << 20)].into_iter()), [true, false]);
        pace.turn(2, now);
        assert_eq!(pace.picks(MOST, [(2, true, 85 << 20), (3, true, 1 << 20)].into_iter()), [true, false]);
    }

    #[test]
    fn what_has_no_stretch_elsewhere_stays_where_it_is() {
        // Two heaps of 16 with 6 free each, in stretches of 3: 12 are free, and none of them takes 4.
        let torn = || {
            let mut s = Stretches::of(16);
            assert_eq!([3, 5, 3, 5].map(|n| s.take(n)), [Some(0), Some(3), Some(8), Some(11)]);
            s.give(0, 3);
            s.give(8, 3);
            s
        };
        assert!(!all_fit(&[4], vec![torn(), torn()]));
        assert!(all_fit(&[3, 3, 3, 3], vec![torn(), torn()]));
        assert!(!all_fit(&[3, 3, 3, 3, 1], vec![torn(), torn()]));
        assert!(all_fit(&[], Vec::new()) && !all_fit(&[1], Vec::new()));
    }

    fn settle(card: &Card, worker: &mut Worker) -> Vec<u64> {
        let mut done = Vec::new();
        loop {
            worker.turn(card, &mut |d| {
                if let Done::Filled(j) = d {
                    done.push(j.handle);
                }
            });
            if worker.idle(card) {
                return done;
            }
            worker.wait(card);
        }
    }

    /// Textures of the kinds there are in the files: filled by the copying queue in the layout they stay in, with levels of an older one, read back
    /// byte for byte, and their memory dealt out again; and the debug layer has nothing to say.
    #[test]
    fn textures_are_filled_and_read_back_as_they_were_painted() {
        let Some(gpu) = Gpu::get() else { return };
        let card = Card::new(&gpu.device).expect("a card");
        let mut worker = Worker::default();
        for (n, k) in [
            described(3, 512, 256, 1, 10, 98),
            described(3, 256, 256, 3, 9, 71),
            described(3, 60, 36, 1, 1, 28),
            described(3, 128, 128, 6, 8, 95),
            described(4, 64, 64, 32, 7, 28),
            described(3, 2048, 2048, 1, 12, 98),
        ]
        .into_iter()
        .enumerate()
        {
            let l = tiles::layout(&k).expect("a layout");
            let (tiled, painted) = painted(&l, 77 + n as u32);
            let read = Read { bytes: &tiled, offset: 0, image: &l, shift: 0 };
            // The levels from 2 on by themselves (of what has as many), then all, for which those are taken over.
            let first = if l.desc.mips > 4 && !tiles::volume(&l) { 2 } else { 0 };
            let old = Tex::new(&card, &k, &l, first);
            let (upload, done) = card.lay(&old, &read, &read.pieces((first, l.desc.mips)).0).expect("room");
            assert_eq!(done.len() as u32, (l.desc.mips - first) * tiles::slices(&l));
            let now = Instant::now();
            card.send(Job { handle: 1, into: old.clone(), uploads: vec![upload], kept: None, since: now });
            let new = Tex::new(&card, &k, &l, 0);
            let kept: Vec<(u32, u32)> = (first..l.desc.mips).flat_map(|m| (0..tiles::slices(&l)).map(move |s| (m, s))).filter_map(|(m, s)| Card::common(&old, &new, m, s)).collect();
            let uploads = if first > 0 { vec![card.lay(&new, &read, &read.pieces((0, first)).0).expect("room").0] } else { Vec::new() };
            card.send(Job { handle: 2, into: new.clone(), uploads, kept: Some((old.clone(), kept)), since: now });
            assert_eq!(settle(&card, &mut worker), [1, 2]);
            for level in 0..l.desc.mips {
                let want: Vec<u8> = (0..tiles::slices(&l)).flat_map(|s| painted[&(level, s)].clone()).collect();
                assert_eq!(card.read(&new, &l, level).expect("read"), want, "level {level} of {k:?}");
                assert_eq!(card.read(&old, &l, level), (level >= first).then_some(want), "level {level} of the older one");
            }
            // Views, with the file's levels.
            let mut view = [0u32; 10];
            (view[1], view[2], view[4], view[5]) = (if tiles::volume(&l) { 8 } else { 4 }, 0x1688, 1, l.desc.mips - 1);
            if l.desc.mips > 1 {
                let w = old.view(Some(&view)).expect("a view");
                assert_eq!((w[0], w[4], w[5]), (k[8], 1u32.max(first) - first, l.desc.mips - first.max(1)));
            }
            assert!(new.view(None).is_some());
            view[1] = if tiles::volume(&l) { 4 } else { 8 };
            assert!(new.view(Some(&view)).is_none(), "other dimensions");
            view[1] = 9;
            assert_eq!(new.view(Some(&view)).is_some(), l.slices == 6 && !tiles::volume(&l), "a cube");
        }
        println!("{}", card.line());
        let (all, _) = card.memory();
        settle(&card, &mut worker);
        assert_eq!(card.memory(), (all, all), "all of it is free again");
        // (Four of the older ones were asked for the two levels they do not have.)
        assert_eq!((gpu.complaints(), card.counts.failed.load(Relaxed)), (Vec::new(), 4 * 2), "{:?}", lock(&card.failures));
        println!("{:?}", card.budget());
    }

    /// Many textures, most of which go again: those that are left move together, are the same as before, and the memory goes back.
    #[test]
    fn what_is_left_in_many_heaps_moves_into_few() {
        let Some(gpu) = Gpu::get() else { return };
        let card = Card::new(&gpu.device).expect("a card");
        let mut worker = Worker::default();
        let kinds = [described(3, 1024, 1024, 1, 11, 98), described(3, 128, 128, 1, 8, 28)];
        let mut all = Vec::new();
        for n in 0..960u32 {
            let k = kinds[usize::from(n >= 160)];
            let l = tiles::layout(&k).expect("a layout");
            let t = Tex::new(&card, &k, &l, 0);
            // (A few are looked into later.)
            let shown = n % 40 == 7;
            let mut painted_ = BTreeMap::new();
            let mut uploads = Vec::new();
            if shown {
                let (tiled, pieces) = painted(&l, n);
                let read = Read { bytes: &tiled, offset: 0, image: &l, shift: 0 };
                uploads.push(card.lay(&t, &read, &read.pieces((0, l.desc.mips)).0).expect("room").0);
                painted_ = pieces;
            }
            card.send(Job { handle: u64::from(n), into: t.clone(), uploads, kept: None, since: Instant::now() });
            all.push((t, l, painted_));
        }
        settle(&card, &mut worker);
        let (before, _) = card.memory();
        let was: Vec<Arc<Made>> = all.iter().filter(|(.., p)| !p.is_empty()).filter_map(|(t, ..)| t.there()).collect();
        // One of eight stays, among them those that are looked into.
        let mut n = 0;
        all.retain(|(.., p)| {
            n += 1;
            n % 8 == 0 || !p.is_empty()
        });
        let began = Instant::now();
        let mut moved = 0;
        while began.elapsed() < Duration::from_secs(8) {
            worker.turn(&card, &mut |d| moved += usize::from(matches!(d, Done::Moved(_))));
            worker.wait(&card);
            // (What was shown is held for some frames in the game.)
            let (all, free) = card.memory();
            if was.is_empty() && all < before / 3 && free < all / 2 {
                break;
            }
            if began.elapsed() > Duration::from_secs(1) && !was.is_empty() {
                break;
            }
        }
        drop(was);
        while began.elapsed() < Duration::from_secs(8) && card.memory().0 >= before / 3 {
            worker.turn(&card, &mut |d| moved += usize::from(matches!(d, Done::Moved(_))));
            worker.wait(&card);
        }
        println!("{} -> {} MiB, {moved} moved: {}", before >> 20, card.memory().0 >> 20, card.line());
        assert!(moved > 20 && card.memory().0 < before / 3, "{}", card.line());
        settle(&card, &mut worker);
        for (t, l, pieces) in all.iter().filter(|(.., p)| !p.is_empty()) {
            for level in 0..l.desc.mips {
                assert!(card.read(t, l, level).expect("read") == pieces[&(level, 0)], "level {level}");
            }
        }
        assert_eq!((gpu.complaints(), card.counts.failed.load(Relaxed)), (Vec::new(), 0));
    }

    /// Two textures of 5.4 MiB lie in each heap of 16, and a third fits nowhere: a third of the memory is free and none of it is of use. All stay where
    /// they are. (They moved into new heaps again and again.)
    #[test]
    fn what_fits_nowhere_else_does_not_move() {
        let _card_test = crate::d3d::tests::one_at_a_time();
        let Some(gpu) = Gpu::get() else { return };
        let card = Card::new(&gpu.device).expect("a card");
        let mut worker = Worker::default();
        // (11 MiB each: two in a heap of 32, and 10 free that take none. Those of 2,048 by 2,048 lie six in a heap here and leave nothing.)
        let k = described(3, 3072, 2816, 1, 12, 98);
        let l = tiles::layout(&k).expect("a layout");
        let all: Vec<_> = (0..20).map(|_| Tex::new(&card, &k, &l, 0)).collect();
        for (n, t) in all.iter().enumerate() {
            card.send(Job { handle: n as u64, into: t.clone(), uploads: Vec::new(), kept: None, since: Instant::now() });
        }
        let (began, mut moved) = (Instant::now(), 0);
        while began.elapsed() < Duration::from_secs(3) {
            worker.turn(&card, &mut |d| moved += usize::from(matches!(d, Done::Moved(_))));
            worker.wait(&card);
        }
        println!("{moved} moved: {}", card.line());
        assert!(all.iter().all(|t| t.there().is_some()) && card.memory().1 >= 2 * HEAP[1], "{}", card.line());
        assert_eq!((moved, card.counts.emptied.load(Relaxed)), (0, 0), "{}", card.line());
        assert_eq!((gpu.complaints(), card.counts.failed.load(Relaxed)), (Vec::new(), 0));
    }

    /// A texture has its place before the card fills it, and may have to leave that in between: what it is filled with then goes to where it lies next.
    #[test]
    fn one_that_moves_before_it_is_filled_is_filled_where_it_lies_then() {
        let Some(gpu) = Gpu::get() else { return };
        let card = Card::new(&gpu.device).expect("a card");
        let mut worker = Worker::default();
        let k = described(3, 256, 256, 1, 9, 98);
        let l = tiles::layout(&k).expect("a layout");
        let (tiled, pieces) = painted(&l, 11);
        let read = Read { bytes: &tiled, offset: 0, image: &l, shift: 0 };
        let same = |t: &Tex| (0..l.desc.mips).all(|level| card.read(t, &l, level).expect("read") == pieces[&(level, 0)]);
        for filled_before in [false, true] {
            // (As the thread that lays its rows out leaves it.)
            let t = Tex::new(&card, &k, &l, 0);
            let upload = card.lay(&t, &read, &read.pieces((0, l.desc.mips)).0).expect("room").0;
            let was = t.there().expect("a texture").place;
            let mut job = Some(Job { handle: 1, into: t.clone(), uploads: vec![upload], kept: None, since: Instant::now() });
            if filled_before {
                card.send(job.take().expect("a job"));
                settle(&card, &mut worker);
            }
            // Its heap is to become empty, and the worker sends what lies there elsewhere; only then the rows come.
            lock(&card.heaps).iter_mut().flatten().flatten().for_each(|h| h.closing = Some(Instant::now()));
            lock(&card.moves).push_back(Arc::downgrade(&t));
            worker.moves(&card);
            job.into_iter().for_each(|j| card.send(j));
            settle(&card, &mut worker);
            assert!(t.there().expect("a texture").place != was, "it lies elsewhere");
            assert!(same(&t), "filled before it moved: {filled_before}");
        }
        assert_eq!((gpu.complaints(), card.counts.failed.load(Relaxed)), (Vec::new(), 0));
    }

    /// ... and may have to leave the next place as well, before the card is through with the first move: only the last place counts.
    #[test]
    fn one_that_moves_twice_before_it_is_filled_is_filled_where_it_stays() {
        let Some(gpu) = Gpu::get() else { return };
        let card = Card::new(&gpu.device).expect("a card");
        let mut worker = Worker::default();
        let k = described(3, 256, 256, 1, 9, 98);
        let l = tiles::layout(&k).expect("a layout");
        let (tiled, pieces) = painted(&l, 13);
        let read = Read { bytes: &tiled, offset: 0, image: &l, shift: 0 };
        let t = Tex::new(&card, &k, &l, 0);
        let upload = card.lay(&t, &read, &read.pieces((0, l.desc.mips)).0).expect("room").0;
        let place = || t.there().expect("a texture").place;
        let mut places = vec![place()];
        for _ in 0..2 {
            lock(&card.heaps).iter_mut().flatten().flatten().for_each(|h| h.closing = Some(Instant::now()));
            lock(&card.moves).push_back(Arc::downgrade(&t));
            worker.moves(&card);
            places.push(place());
        }
        assert!(places[0] != places[1] && places[1] != places[2] && worker.flights.len() == 2, "{places:?}");
        // The card is through with the first move, and what fills the texture comes before the worker hears of the second.
        let first = worker.flights[0].value;
        // SAFETY: our fence; without an event the call returns when it has come so far.
        unsafe { card.fence.SetEventOnCompletion(first, HANDLE::default()) }.expect("the first move");
        worker.land(&card, first, &mut |_| ());
        assert_eq!(place(), places[2], "it stays where it was sent last");
        card.send(Job { handle: 1, into: t.clone(), uploads: vec![upload], kept: None, since: Instant::now() });
        settle(&card, &mut worker);
        assert_eq!(place(), places[2]);
        assert!((0..l.desc.mips).all(|level| card.read(&t, &l, level).expect("read") == pieces[&(level, 0)]));
        assert_eq!((gpu.complaints(), card.counts.failed.load(Relaxed)), (Vec::new(), 0));
    }

    /// While the card is behind, what comes waits for the next list and goes in it together; the order stays, and nothing is lost.
    #[test]
    fn a_card_that_is_behind_gets_few_lists_with_much_in_them() {
        let Some(gpu) = Gpu::get() else { return };
        let card = Card::new(&gpu.device).expect("a card");
        let mut worker = Worker::default();
        // SAFETY: a plain creation.
        let gate: ID3D12Fence = unsafe { gpu.device.CreateFence(0, D3D12_FENCE_FLAG_NONE) }.expect("a fence");
        // SAFETY: our queue and fence.
        unsafe { card.queue.Wait(&gate, 1) }.expect("a wait");
        let k = described(3, 60, 36, 1, 1, 28);
        let l = tiles::layout(&k).expect("a layout");
        let (tiled, painted) = painted(&l, 9);
        let read = Read { bytes: &tiled, offset: 0, image: &l, shift: 0 };
        let mut textures = Vec::new();
        let mut order = Vec::new();
        let mut take = |d: Done| {
            if let Done::Filled(j) = d {
                order.push(j.handle);
            }
        };
        for n in 0..200 {
            let t = Tex::new(&card, &k, &l, 0);
            let upload = card.lay(&t, &read, &read.pieces((0, l.desc.mips)).0).expect("room").0;
            card.send(Job { handle: n, into: t.clone(), uploads: vec![upload], kept: None, since: Instant::now() });
            worker.turn(&card, &mut take);
            textures.push(t);
        }
        assert_eq!((worker.flights.len(), lock(&card.jobs).len()), (FLYING, 200 - FLYING));
        // SAFETY: our fence.
        unsafe { gate.Signal(1) }.expect("a signal");
        while !worker.idle(&card) {
            worker.wait(&card);
            worker.turn(&card, &mut take);
        }
        assert_eq!(order, (0..200).collect::<Vec<u64>>());
        assert_eq!(card.counts.lists.load(Relaxed), FLYING as u64 + 1, "the rest goes in one");
        assert!(textures.iter().all(|t| card.read(t, &l, 0).as_ref() == Some(&painted[&(0, 0)])));
        assert_eq!((gpu.complaints(), card.counts.failed.load(Relaxed)), (Vec::new(), 0));
    }

    /// Of an sRGB texture and one without a kind of numbers, views of every kind its bits are read as.
    #[test]
    fn a_texture_shows_as_any_of_its_family() {
        let Some(gpu) = Gpu::get() else { return };
        let card = Card::new(&gpu.device).expect("a card");
        for (format, views, not) in [(99, vec![98, 99, 0], 71), (70, vec![71, 72], 0), (29, vec![28, 29, 30], 24)] {
            let k = described(3, 64, 64, 1, 7, format);
            let t = Tex::new(&card, &k, &tiles::layout(&k).expect("a layout"), 1);
            let made = t.there().expect("a texture");
            let heap: ID3D12DescriptorHeap = {
                let desc = D3D12_DESCRIPTOR_HEAP_DESC { Type: D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV, NumDescriptors: 1, ..Default::default() };
                // SAFETY: a plain creation.
                unsafe { gpu.device.CreateDescriptorHeap(&desc) }.expect("a heap")
            };
            let view = |f: u32| t.view(Some(&[f, 4, 0x1688, 0, 0, 7, 0, 0, 0, 0]));
            for f in views {
                let w = view(f).unwrap_or_else(|| panic!("{format} as {f}"));
                assert_eq!((w[4], w[5]), (0, 6));
                let desc = super::super::textures::as_desc::<D3D12_SHADER_RESOURCE_VIEW_DESC, 10>(&w);
                // SAFETY: a view of a live texture in a heap of ours.
                unsafe { gpu.device.CreateShaderResourceView(&made.resource, Some(&desc), heap.GetCPUDescriptorHandleForHeapStart()) };
            }
            assert!(view(not).is_none(), "{format} as {not}");
        }
        assert_eq!(gpu.complaints(), Vec::<String>::new());
    }
}
