//! The layouts of our textures in the list being recorded, and the barriers between its commands (`docs/PC_RENDER.md`, "Barriers").
//!
//! The rule that keeps lists independent of each other: every texture is at **home** ([`home`]) when a list begins and when it ends. Home
//! is good for reading and copying from on any queue, so only what is written leaves it, and depth.
//!
//! * What shaders write is what the engine says: its barriers, and its note of the first state it wants a texture in in a segment
//!   ([`Tracker::state`]). That is remembered over the ends of our lists ([`Tracker::enter`]).
//! * A target is one as long as it is bound ([`Tracker::bind`]): the next draw into something else, a dispatch or a copy takes it back to
//!   what the engine said of it. So the engine's own barriers for its targets are not needed, and neither is its book-keeping of them.
//!
//! Home was `COMMON` once. A card of AMD's unpacks what it had packed (its colours and depth) for that one each time, 20 to 38 us for a target of
//! 1280x720 against 5 to 10 for the layout everybody may read and copy from (measured in `textures.rs`, `what_other_formats_cost`). So what is
//! copied into has a layout of its own ([`Layout::Filled`]), and `COMMON` is for libraries that are told a texture is in it ([`Layout::Lent`]).
//!
//! What a barrier waits for is everything in front of it: the engine's own lists do that too where it counts (its caches are flushed whole),
//! and it is right for every case. It costs this card 1 us, and no less with fewer stages. What does count is that a texture's barrier says
//! exactly what is done in the layout it is written in ([`Layout::uses`]): "anything by anybody" on both sides took 2.6 us instead of a half
//! (measured in `barriers_cost.rs`), and there are some hundred in a frame.
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

use windows::Win32::Graphics::Direct3D12::*;

use super::decode::Part;
use super::fast::Map;
use super::live::Live;
use super::waits::Waits;
use super::textures::Tex;

/// A layout a texture of ours can have.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub(crate) enum Layout {
    Home,
    /// Shaders write it.
    Written,
    Target,
    Depth,
    /// Depth that is tested against and may be read by shaders at the same time.
    DepthRead,
    /// Copied into.
    Filled,
    /// In the hands of a library, which takes it as it is told ([`Tracker::lend`]).
    Lent,
}

/// The layout of a texture at home. (`LARP_PC_HOME=common`: as it was.)
pub(crate) fn home() -> D3D12_BARRIER_LAYOUT {
    static HOME: std::sync::LazyLock<D3D12_BARRIER_LAYOUT> = std::sync::LazyLock::new(|| {
        let common = std::env::var("LARP_PC_HOME").is_ok_and(|v| v.trim() == "common");
        if common { D3D12_BARRIER_LAYOUT_COMMON } else { D3D12_BARRIER_LAYOUT_GENERIC_READ }
    });
    *HOME
}

/// What is done with a texture at home is said to be reading alone. "Anything" (`COMMON`) is allowed for its layout too, but then an RX 6800 let the next
/// pass read a target it had packed before all of it was there (12/26/2026; one channel of 16 bits, 480x270, blurred to and fro by four draws in turn): whole
/// blocks of 8x8 texels came out as anything, and black and white patches stood in the picture at 3840x2160. `LARP_PC_HOME_READS=0`: as it was.
fn reads() -> bool {
    static SET: Live = Live::new("LARP_PC_HOME_READS");
    SET.get() != Some(0) && home() == D3D12_BARRIER_LAYOUT_GENERIC_READ
}

impl Layout {
    fn api(self) -> D3D12_BARRIER_LAYOUT {
        match self {
            Layout::Home => home(),
            Layout::Written => D3D12_BARRIER_LAYOUT_UNORDERED_ACCESS,
            Layout::Target => D3D12_BARRIER_LAYOUT_RENDER_TARGET,
            Layout::Depth => D3D12_BARRIER_LAYOUT_DEPTH_STENCIL_WRITE,
            Layout::DepthRead => D3D12_BARRIER_LAYOUT_DIRECT_QUEUE_GENERIC_READ,
            Layout::Filled => D3D12_BARRIER_LAYOUT_COPY_DEST,
            Layout::Lent => D3D12_BARRIER_LAYOUT_COMMON,
        }
    }

    /// Who does something with a texture in this layout, and what.
    fn uses(self) -> (D3D12_BARRIER_SYNC, D3D12_BARRIER_ACCESS) {
        match self {
            // (Said as what it is: read by programs, and copied from.)
            Layout::Home if reads() => (D3D12_BARRIER_SYNC_ALL, D3D12_BARRIER_ACCESS(D3D12_BARRIER_ACCESS_SHADER_RESOURCE.0 | D3D12_BARRIER_ACCESS_COPY_SOURCE.0)),
            // (Read by anybody, and copied from.)
            Layout::Home | Layout::Lent => (D3D12_BARRIER_SYNC_ALL, D3D12_BARRIER_ACCESS_COMMON),
            Layout::Written => (
                D3D12_BARRIER_SYNC(D3D12_BARRIER_SYNC_ALL_SHADING.0 | D3D12_BARRIER_SYNC_CLEAR_UNORDERED_ACCESS_VIEW.0),
                D3D12_BARRIER_ACCESS_UNORDERED_ACCESS,
            ),
            Layout::Target => (D3D12_BARRIER_SYNC_RENDER_TARGET, D3D12_BARRIER_ACCESS_RENDER_TARGET),
            Layout::Filled => (D3D12_BARRIER_SYNC_COPY, D3D12_BARRIER_ACCESS_COPY_DEST),
            Layout::Depth => (D3D12_BARRIER_SYNC_DEPTH_STENCIL, D3D12_BARRIER_ACCESS_DEPTH_STENCIL_WRITE),
            Layout::DepthRead => (
                D3D12_BARRIER_SYNC(D3D12_BARRIER_SYNC_DEPTH_STENCIL.0 | D3D12_BARRIER_SYNC_ALL_SHADING.0),
                D3D12_BARRIER_ACCESS(D3D12_BARRIER_ACCESS_DEPTH_STENCIL_READ.0 | D3D12_BARRIER_ACCESS_SHADER_RESOURCE.0),
            ),
        }
    }
}

/// A part of a texture: levels, slices and planes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Range {
    pub(crate) mips: [u32; 2],
    pub(crate) slices: [u32; 2],
    pub(crate) planes: [u32; 2],
}

/// `[mips, slices, planes]` of a texture.
fn shape(tex: &Tex) -> [u32; 3] {
    [tex.title.mips.max(1), tex.title.slices(), tex.planes.max(1)]
}

impl Range {
    pub(crate) fn whole(tex: &Tex) -> Range {
        let [m, s, p] = shape(tex);
        Range { mips: [0, m], slices: [0, s], planes: [0, p] }
    }

    /// The engine's short form of a part (`+0x4dbe170`): first level, plane and slice; their numbers; the texture's levels, or everything.
    pub(crate) fn of_engine(words: [u16; 3], tex: &Tex) -> Range {
        if words[2] >= 0xf000 {
            return Range::whole(tex);
        }
        let [first, count, _] = words.map(u32::from);
        Range { mips: [first & 0xf, count & 0xf], slices: [first >> 5, count >> 5], planes: [first >> 4 & 1, 1 + (count >> 4 & 1)] }.within(tex)
    }

    /// A barrier's `D3D12_BARRIER_SUBRESOURCE_RANGE`.
    pub(crate) fn of_barrier(sub: [u32; 6], tex: &Tex) -> Range {
        let [mips, slices, _] = shape(tex);
        if sub[1] != 0 {
            return Range { mips: [sub[0], sub[1]], slices: [sub[2], sub[3]], planes: [sub[4], sub[5]] }.within(tex);
        }
        if sub[0] == u32::MAX {
            return Range::whole(tex);
        }
        Range::one(sub[0], mips, slices).within(tex)
    }

    /// The subresource of number `n`.
    pub(crate) fn one(n: u32, mips: u32, slices: u32) -> Range {
        Range { mips: [n % mips, 1], slices: [n / mips % slices, 1], planes: [n / (mips * slices), 1] }
    }

    /// What a target view names, of plane `plane`.
    pub(crate) fn of_part(part: &Part, plane: u32) -> Range {
        Range { mips: [part.first_mip, part.mips], slices: [part.first_slice, part.slices], planes: [plane, 1] }
    }

    fn within(self, tex: &Tex) -> Range {
        let cut = |[first, count]: [u32; 2], of: u32| {
            let first = first.min(of);
            [first, count.min(of - first)]
        };
        let [m, s, p] = shape(tex);
        Range { mips: cut(self.mips, m), slices: cut(self.slices, s), planes: cut(self.planes, p) }
    }

    /// The numbers of its subresources in a texture of `mips` levels and `slices` slices.
    fn each(self, mips: u32, slices: u32) -> impl Iterator<Item = usize> {
        let run = |[first, count]: [u32; 2]| first..first + count;
        run(self.planes).flat_map(move |p| run(self.slices).flat_map(move |s| run(self.mips).map(move |m| (m + mips * (s + slices * p)) as usize)))
    }

    fn api(self) -> D3D12_BARRIER_SUBRESOURCE_RANGE {
        D3D12_BARRIER_SUBRESOURCE_RANGE {
            IndexOrFirstMipLevel: self.mips[0],
            NumMipLevels: self.mips[1],
            FirstArraySlice: self.slices[0],
            NumArraySlices: self.slices[1],
            FirstPlane: self.planes[0],
            NumPlanes: self.planes[1],
        }
    }
}

struct State {
    tex: Arc<Tex>,
    /// Of each subresource: the layout it has, and the one the engine said.
    now: Box<[Layout]>,
    want: Box<[Layout]>,
    /// The list being recorded may write it.
    wrote: bool,
    /// Of each subresource: the state the engine wanted it in first in this segment (and one more), as long as nothing was done with it since ([`Tracker::first`]).
    fresh: Box<[u8]>,
    /// The engine drew into it or wrote it in this segment. (Copies and what libraries do are none of that.)
    left: bool,
}

/// A bound target: the texture, its part and the layout it must have.
#[derive(Clone)]
pub(crate) struct Bound {
    pub(crate) tex: Arc<Tex>,
    pub(crate) range: Range,
    pub(crate) layout: Layout,
}

impl Bound {
    /// For people.
    pub(crate) fn says(&self) -> String {
        format!("tex{}:{:?}", self.tex.id, self.layout)
    }
}

/// One texture barrier to come. Of a depth texture whose twins shaders write ([`Tex::twins`]), [`Layout::Written`] is the twins': the texture
/// itself is at home meanwhile, and the texels go to the other side when that one is next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Change {
    resource: usize,
    /// What shaders write in place of each of its planes (0: the texture has none such).
    twins: [usize; 2],
    /// The levels and slices there are.
    of: [u32; 2],
    from: Layout,
    to: Layout,
    /// `None`: all of it.
    range: Option<Range>,
    /// Nothing in this list has touched the part: there is nothing to wait for ([`fresh`]).
    fresh: bool,
}

/// The state shaders write a texture in, as the engine's note of a first use has it.
pub(crate) const WRITTEN_FIRST: u8 = 5;

/// Which first uses of a texture wait for nothing: a bit for each of the engine's states. A texture that leaves home waited for all programs before, for one
/// of them might still read it. But the engine tells of its first use in a segment, a list of ours begins with a wait for everything, and what nobody has
/// touched since then nobody reads: small programs with nothing to do with each other run side by side. `LARP_PC_FRESH=0`: as it was.
fn fresh() -> u64 {
    static SET: Live = Live::new("LARP_PC_FRESH");
    SET.get().unwrap_or(0)
}

/// What became of first uses, by the engine's state: the layout they went to with nothing between (the last: none).
static FIRSTS: [[AtomicU64; 8]; 64] = [const { [const { AtomicU64::new(0) }; 8] }; 64];

/// `LARP_PC_FRESH_COUNT=1`: they are counted, whatever is made of them.
fn counted() -> bool {
    static SET: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| std::env::var("LARP_PC_FRESH_COUNT").is_ok_and(|v| v == "1"));
    *SET
}

/// The counts, for the log.
fn firsts() -> String {
    let all = FIRSTS.iter().enumerate().filter_map(|(state, to)| {
        let n: Vec<u64> = to.iter().map(|n| n.load(Relaxed)).collect();
        n.iter().any(|&n| n != 0).then(|| format!("{state}: {n:?}"))
    });
    all.collect::<Vec<_>>().join(", ")
}

/// The texture barriers to come. Those of one batch go into one call, in no order; what changes a part a second time waits for the next.
#[derive(Default)]
struct Pending {
    changes: Vec<Change>,
    /// Where the last batch begins, and those before it.
    batch: usize,
    before: Vec<usize>,
}

impl Pending {
    /// `true`: two changes of a part took each other back, but what was written between must still be seen.
    fn push(&mut self, c: Change) -> bool {
        if let Some(i) = self.changes[self.batch..].iter().position(|o| o.resource == c.resource && o.meets(&c)) {
            let i = self.batch + i;
            if self.changes[i].range == c.range {
                debug_assert_eq!(self.changes[i].to, c.from);
                self.changes[i].to = c.to;
                if self.changes[i].from == c.to {
                    self.changes.swap_remove(i);
                    return true;
                }
                return false;
            }
            self.before.push(self.batch);
            self.batch = self.changes.len();
        }
        self.changes.push(c);
        false
    }
}

/// The barrier of a part that nothing was done with in this list: only its layout changes.
fn barrier_of_fresh(c: &Change) -> D3D12_TEXTURE_BARRIER {
    D3D12_TEXTURE_BARRIER { SyncBefore: D3D12_BARRIER_SYNC_NONE, AccessBefore: D3D12_BARRIER_ACCESS_NO_ACCESS, ..barrier(c.resource, c.from, c.to, c.range) }
}

/// One texture barrier.
fn barrier(resource: usize, from: Layout, to: Layout, range: Option<Range>) -> D3D12_TEXTURE_BARRIER {
    let ((mut before, wrote), (mut after, does)) = (from.uses(), to.uses());
    // Between programs that write a texture and those that read it, said as exactly that (we have no clears of unordered views). `LARP_PC_HOME_SHADING=0`:
    // everybody at home, as it was; 2: with clears named beside shading. What each takes: `what_waits_cost`.
    static SHADING: Live = Live::new("LARP_PC_HOME_SHADING");
    if matches!((from, to), (Layout::Home, Layout::Written) | (Layout::Written, Layout::Home)) && reads() && SHADING.get() != Some(0) {
        let of = |l| match l {
            Layout::Home => D3D12_BARRIER_SYNC(D3D12_BARRIER_SYNC_ALL_SHADING.0 | D3D12_BARRIER_SYNC_COPY.0),
            _ if SHADING.get() == Some(2) => D3D12_BARRIER_SYNC(D3D12_BARRIER_SYNC_ALL_SHADING.0 | D3D12_BARRIER_SYNC_CLEAR_UNORDERED_ACCESS_VIEW.0),
            _ => D3D12_BARRIER_SYNC_ALL_SHADING,
        };
        (before, after) = (of(from), of(to));
    }
    D3D12_TEXTURE_BARRIER {
        SyncBefore: before,
        SyncAfter: after,
        AccessBefore: wrote,
        AccessAfter: does,
        LayoutBefore: from.api(),
        LayoutAfter: to.api(),
        // SAFETY: the texture's own pointer, which its state keeps alive; it is only lent (nothing counts it).
        pResource: unsafe { std::mem::transmute::<usize, std::mem::ManuallyDrop<Option<ID3D12Resource>>>(resource) },
        Subresources: range.map_or(D3D12_BARRIER_SUBRESOURCE_RANGE { IndexOrFirstMipLevel: u32::MAX, ..Default::default() }, Range::api),
        Flags: D3D12_TEXTURE_BARRIER_FLAG_NONE,
    }
}

/// What comes behind it waits for the shaders of the draws before it; no texture changes its layout. (Unordered access on both sides: a write behind a
/// write, which waits whatever a driver makes of reads, and no target's access, whose caches would be written back each time.)
///
/// # Safety
/// An open list.
pub(super) unsafe fn after_the_draws(list: &ID3D12GraphicsCommandList7) {
    let shaders = D3D12_BARRIER_SYNC_VERTEX_SHADING | D3D12_BARRIER_SYNC_PIXEL_SHADING;
    let all = D3D12_GLOBAL_BARRIER {
        SyncBefore: shaders,
        SyncAfter: shaders,
        AccessBefore: D3D12_BARRIER_ACCESS_UNORDERED_ACCESS,
        AccessAfter: D3D12_BARRIER_ACCESS_UNORDERED_ACCESS,
    };
    let group = [D3D12_BARRIER_GROUP { Type: D3D12_BARRIER_TYPE_GLOBAL, NumBarriers: 1, Anonymous: D3D12_BARRIER_GROUP_0 { pGlobalBarriers: &all } }];
    // SAFETY: the caller's, and a barrier that is there for the call.
    unsafe { list.Barrier(&group) };
}

/// What of all that was written so far has to be seen by what comes, beside the textures that change their layout.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
enum Wait {
    #[default]
    Nothing,
    /// What copies wrote. Behind a small dispatch 0.7 us where everything takes 3.9 (`what_barriers_cost`).
    Copies,
    /// What programs wrote: all the engine means when it says so itself. (What is written otherwise is written by commands of ours, copies and
    /// structures for rays, and each of those asks for [`Wait::Everything`] itself. A target is written back when it changes its layout.) Everything
    /// for everything has the card write back its colours and its depth too: 3.9 us in place of 1.9 behind a small dispatch, 9.4 in place of 8.3
    /// behind a large one (`what_waits_cost`), and there are up to a thousand of them in a frame.
    Programs,
    /// What programs and what copies wrote.
    Both,
    Everything,
}

impl Wait {
    fn api(self) -> D3D12_GLOBAL_BARRIER {
        match self {
            Wait::Copies => D3D12_GLOBAL_BARRIER {
                SyncBefore: D3D12_BARRIER_SYNC_COPY,
                SyncAfter: D3D12_BARRIER_SYNC_ALL,
                AccessBefore: D3D12_BARRIER_ACCESS_COPY_DEST,
                AccessAfter: D3D12_BARRIER_ACCESS_COMMON,
            },
            Wait::Both => {
                let (programs, copies) = (Wait::Programs.api(), Wait::Copies.api());
                D3D12_GLOBAL_BARRIER {
                    SyncBefore: D3D12_BARRIER_SYNC(programs.SyncBefore.0 | copies.SyncBefore.0),
                    AccessBefore: D3D12_BARRIER_ACCESS(programs.AccessBefore.0 | copies.AccessBefore.0),
                    ..programs
                }
            }
            Wait::Programs => D3D12_GLOBAL_BARRIER {
                SyncBefore: D3D12_BARRIER_SYNC(D3D12_BARRIER_SYNC_ALL_SHADING.0 | D3D12_BARRIER_SYNC_CLEAR_UNORDERED_ACCESS_VIEW.0 | D3D12_BARRIER_SYNC_EXECUTE_INDIRECT.0),
                SyncAfter: D3D12_BARRIER_SYNC_ALL,
                // (The numbers the card took from memory are writes' too: they may be written anew behind this.)
                AccessBefore: D3D12_BARRIER_ACCESS(D3D12_BARRIER_ACCESS_UNORDERED_ACCESS.0 | D3D12_BARRIER_ACCESS_INDIRECT_ARGUMENT.0),
                AccessAfter: D3D12_BARRIER_ACCESS_COMMON,
            },
            _ => D3D12_GLOBAL_BARRIER {
                SyncBefore: D3D12_BARRIER_SYNC_ALL,
                SyncAfter: D3D12_BARRIER_SYNC_ALL,
                AccessBefore: D3D12_BARRIER_ACCESS_COMMON,
                AccessAfter: D3D12_BARRIER_ACCESS_COMMON,
            },
        }
    }

    /// This one and that one.
    fn and(self, other: Wait) -> Wait {
        match (self, other) {
            (Wait::Copies, Wait::Programs) | (Wait::Programs, Wait::Copies) => Wait::Both,
            (a, b) => a.max(b),
        }
    }

    /// `LARP_PC_WAIT_COPIES=0`: everything for everything behind copies, as before.
    fn of_copies(self) -> Wait {
        static SET: Live = Live::new("LARP_PC_WAIT_COPIES");
        if SET.get() == Some(0) { Wait::Everything } else { self }
    }

    /// `LARP_PC_WAIT_PROGRAMS=0`: everything for everything each time, as before.
    fn of_the_engine() -> Wait {
        static SET: Live = Live::new("LARP_PC_WAIT_PROGRAMS");
        if SET.get() == Some(0) { Wait::Everything } else { Wait::Programs }
    }
}

/// One call's barriers: what was written so far is seen (`wait`), and these layouts change.
fn put(list: &ID3D12GraphicsCommandList7, wait: Wait, textures: &[D3D12_TEXTURE_BARRIER]) -> bool {
    put_as_said(list, wait, &Waits::default(), textures)
}

/// The same, and what comes waits for what the engine said, too (`said`).
fn put_as_said(list: &ID3D12GraphicsCommandList7, wait: Wait, said: &Waits, textures: &[D3D12_TEXTURE_BARRIER]) -> bool {
    let wait = if said.whole() { Wait::Everything } else { wait };
    let mut all = [D3D12_GLOBAL_BARRIER::default(); super::waits::MOST + 1];
    let mut n = 0;
    // (Behind a wait for everything nothing is left to say.)
    let said = said.api().filter(|_| wait != Wait::Everything);
    for (to, b) in all.iter_mut().zip((wait != Wait::Nothing).then(|| wait.api()).into_iter().chain(said)) {
        *to = b;
        n += 1;
    }
    let mut groups = Vec::with_capacity(2);
    if n != 0 {
        groups.push(D3D12_BARRIER_GROUP {
            Type: D3D12_BARRIER_TYPE_GLOBAL,
            NumBarriers: n,
            Anonymous: D3D12_BARRIER_GROUP_0 { pGlobalBarriers: all.as_ptr() },
        });
    }
    if !textures.is_empty() {
        groups.push(D3D12_BARRIER_GROUP {
            Type: D3D12_BARRIER_TYPE_TEXTURE,
            NumBarriers: textures.len() as u32,
            Anonymous: D3D12_BARRIER_GROUP_0 { pTextureBarriers: textures.as_ptr() },
        });
    }
    if !groups.is_empty() {
        // SAFETY: the arrays live for the call, the textures in the tracker's states.
        unsafe { list.Barrier(&groups) };
    }
    !groups.is_empty()
}

/// What stands between two lists that draw into the same targets (a measurement): 1 all of it, as [`Tracker`] writes it; 2 the way home and back without the
/// wait for everything; 3 that wait alone; 4 a wait for programs alone; 5 all of it for the depth alone, 6 for the colours alone.
#[cfg(test)]
pub(crate) fn a_border(list: &ID3D12GraphicsCommandList7, colours: &[usize], depth: usize, how: u32) {
    let colours = colours.iter().filter(|_| matches!(how, 1 | 2 | 6)).map(|&t| (t, Layout::Target));
    let all: Vec<_> = colours.chain((matches!(how, 1 | 2 | 5)).then_some((depth, Layout::Depth))).collect();
    put(list, Wait::Nothing, &all.iter().map(|&(t, l)| barrier(t, l, Layout::Home, None)).collect::<Vec<_>>());
    let wait = match how {
        1 | 3 | 5 | 6 => Wait::Everything,
        4 => Wait::Programs,
        _ => Wait::Nothing,
    };
    put(list, wait, &all.iter().map(|&(t, l)| barrier(t, Layout::Home, l, None)).collect::<Vec<_>>());
}

/// Copies something into a whole texture that is at home, and leaves it there.
#[cfg(test)]
pub(crate) fn fill_at_home(list: &ID3D12GraphicsCommandList7, texture: &ID3D12Resource, copy: impl FnOnce(&ID3D12GraphicsCommandList7)) {
    let of = windows::core::Interface::as_raw(texture) as usize;
    put(list, Wait::Nothing, &[barrier(of, Layout::Home, Layout::Filled, None)]);
    copy(list);
    put(list, Wait::Nothing, &[barrier(of, Layout::Filled, Layout::Home, None)]);
}

/// Textures at home are lent to a library, whole, in a list that is none of the engine's; or they come `back`.
pub(crate) fn lent(list: &ID3D12GraphicsCommandList7, textures: &[ID3D12Resource], back: bool) {
    let (from, to) = if back { (Layout::Lent, Layout::Home) } else { (Layout::Home, Layout::Lent) };
    let all: Vec<_> = textures.iter().map(|t| barrier(windows::core::Interface::as_raw(t) as usize, from, to, None)).collect();
    put(list, if back { Wait::Everything } else { Wait::Nothing }, &all);
}

/// Copies the parts of a texture whose twins take over, or give back.
fn hand_over(list: &ID3D12GraphicsCommandList7, c: &Change) {
    let [mips, slices] = c.of;
    for i in c.parts().each(mips, slices) {
        let (plane, of_plane) = (i as u32 / (mips * slices), i as u32 % (mips * slices));
        let place = |resource: usize, part: u32| D3D12_TEXTURE_COPY_LOCATION {
            // SAFETY: as in [`barrier`].
            pResource: unsafe { std::mem::transmute::<usize, std::mem::ManuallyDrop<Option<ID3D12Resource>>>(resource) },
            Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
            Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: part },
        };
        // (A twin has the one plane it stands for.)
        let (own, twin) = (place(c.resource, i as u32), place(c.twins[plane as usize], of_plane));
        let (to, from) = if c.to == Layout::Written { (twin, own) } else { (own, twin) };
        // SAFETY: a plane and a texture of the same shape and family, one at home and the other to be filled.
        unsafe { list.CopyTextureRegion(&to, 0, 0, 0, &from, None) };
    }
}

impl Change {
    /// It hands the texels to the twins or back.
    fn hands_over(&self) -> bool {
        self.twins[0] != 0 && (self.from == Layout::Written) != (self.to == Layout::Written)
    }

    /// The part it is of, of a texture with twins.
    fn parts(&self) -> Range {
        let planes = 1 + u32::from(self.twins[1] != 0);
        self.range.unwrap_or(Range { mips: [0, self.of[0]], slices: [0, self.of[1]], planes: [0, planes] })
    }

    /// The barriers of the twins for its part.
    fn of_twins(&self, from: Layout, to: Layout) -> impl Iterator<Item = D3D12_TEXTURE_BARRIER> {
        let (twins, of, parts) = (self.twins, self.range, self.parts());
        (parts.planes[0]..parts.planes[0] + parts.planes[1])
            .map(move |plane| barrier(twins[plane as usize], from, to, of.map(|r| Range { planes: [0, 1], ..r })))
    }

    /// Whether the two have a subresource in common (of the same texture).
    fn meets(&self, other: &Change) -> bool {
        let (Some(a), Some(b)) = (self.range, other.range) else { return true };
        let runs = [(a.mips, b.mips), (a.slices, b.slices), (a.planes, b.planes)];
        runs.iter().all(|(x, y)| x[0] < y[0] + y[1] && y[0] < x[0] + x[1])
    }
}

/// Since the start (one recorder's).
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Counts {
    pub(crate) emitted: u64,
    pub(crate) textures: u64,
    pub(crate) entered: u64,
    /// Parts of depth textures copied to what shaders write, or back.
    pub(crate) handed: u64,
}

/// Since the start, over all recorders: calls by what they wait for beside layouts ([`Wait`]), without and with layouts that change;
/// and changes by the layouts before and after. (A thousand calls in a frame: one place for all of them costs nothing that shows.)
static CALLS: [[AtomicU64; 2]; 5] = [const { [const { AtomicU64::new(0) }; 2] }; 5];
static KINDS: [[AtomicU64; 7]; 7] = [const { [const { AtomicU64::new(0) }; 7] }; 7];

fn count(wait: Wait, of: &[Change]) {
    CALLS[wait as usize][usize::from(!of.is_empty())].fetch_add(1, Relaxed);
    of.iter().for_each(|c| _ = KINDS[c.from as usize][c.to as usize].fetch_add(1, Relaxed));
}

/// For the log.
pub(crate) fn line() -> String {
    const NAMES: [&str; 7] = ["home", "written", "target", "depth", "depth read", "filled", "lent"];
    let calls = CALLS.each_ref().map(|c| c.each_ref().map(|n| n.load(Relaxed)));
    let mut kinds: Vec<(u64, String)> = Vec::new();
    for (from, of) in KINDS.iter().enumerate() {
        kinds.extend(of.iter().enumerate().map(|(to, n)| (n.load(Relaxed), format!("{} to {}", NAMES[from], NAMES[to]))).filter(|k| k.0 != 0));
    }
    kinds.sort_by(|a, b| b.cmp(a));
    let kinds: Vec<String> = kinds.into_iter().map(|(n, what)| format!("{n} {what}")).collect();
    format!(
        "waits: for programs {} alone and {} with layouts, for everything {} and {}, for layouts only {}, for copies {} and {}, for both {} and {}; {}; first uses by state (to home, written, target, depth, depth read, filled, lent, none): {}",
        calls[2][0], calls[2][1], calls[4][0], calls[4][1], calls[0][1], calls[1][0], calls[1][1], calls[3][0], calls[3][1], kinds.join(", "), firsts()
    )
}

/// See the module. One for each context.
#[derive(Default)]
pub(crate) struct Tracker {
    states: Map<u32, State>,
    bound: Vec<Bound>,
    /// The bound targets are in their layouts.
    settled: bool,
    pending: Pending,
    /// What of all that was written before must be seen by what comes.
    wait: Wait,
    /// What was put in front of the call that comes, for the list of a frame.
    pub(crate) last: String,
    pub(crate) counts: Counts,
    /// What the engine said that its next command waits for ([`super::waits`]).
    said: Waits,
}

impl Tracker {
    /// Changes the layout of a part: one barrier where all of it was in one layout, else one for each subresource.
    fn turn(pending: &mut Pending, wait: &mut Wait, state: &mut State, range: Range, to: impl Fn(usize) -> Layout) {
        let [mips, slices, _] = shape(&state.tex);
        let resource = windows::core::Interface::as_raw(&state.tex.resource) as usize;
        let twins = state.tex.twins.each_ref().map(|t| t.as_ref().map_or(0, |t| windows::core::Interface::as_raw(t) as usize));
        let of = [mips, slices];
        let mut each = range.each(mips, slices);
        let Some(first) = each.next() else { return };
        state.wrote |= range.each(mips, slices).any(|i| !matches!(to(i), Layout::Home | Layout::Lent));
        state.left |= range.each(mips, slices).any(|i| !matches!(to(i), Layout::Home | Layout::Lent | Layout::Filled));
        let (from, target) = (state.now[first], to(first));
        // (Whatever this is, the part is touched now.)
        let mut new = true;
        for i in range.each(mips, slices) {
            let was = std::mem::take(&mut state.fresh[i]);
            new &= was != 0 && fresh() >> (was - 1) & 1 != 0;
            if was != 0 && counted() {
                FIRSTS[usize::from(was - 1)][if state.now[i] == to(i) { 7 } else { to(i) as usize }].fetch_add(1, Relaxed);
            }
        }
        let new = new && twins[0] == 0;
        let alike = each.all(|i| state.now[i] == from && to(i) == target);
        if alike {
            if from != target {
                let whole = range == Range::whole(&state.tex);
                if pending.push(Change { resource, twins, of, from, to: target, range: (!whole).then_some(range), fresh: new && from == Layout::Home }) {
                    *wait = Wait::Everything;
                }
                range.each(mips, slices).for_each(|i| state.now[i] = target);
            }
            return;
        }
        for i in range.each(mips, slices) {
            let (from, to) = (state.now[i], to(i));
            if from != to {
                if pending.push(Change { resource, twins, of, from, to, range: Some(Range::one(i as u32, mips, slices)), fresh: new && from == Layout::Home }) {
                    *wait = Wait::Everything;
                }
                state.now[i] = to;
            }
        }
    }

    fn entry(&mut self, tex: &Arc<Tex>) -> &mut State {
        self.states.entry(tex.id).or_insert_with(|| {
            let n = shape(tex).iter().product::<u32>() as usize;
            State { tex: tex.clone(), now: vec![Layout::Home; n].into(), want: vec![Layout::Home; n].into(), wrote: false, fresh: vec![0; n].into(), left: false }
        })
    }

    /// The engine wants a part in a state (`first`) for the first time in its segment. `now`: as for [`Self::state`].
    pub(crate) fn first(&mut self, tex: &Arc<Tex>, range: Range, first: u8, now: bool) {
        // (In front of a list there is nothing to win: it begins with a wait for everything.)
        if now && (fresh() >> first & 1 != 0 || counted()) {
            let [mips, slices, _] = shape(tex);
            let state = self.entry(tex);
            // (Only what is at home and is not wanted elsewhere: whoever moved it did something with it.)
            range.each(mips, slices).filter(|&i| state.now[i] == Layout::Home && state.want[i] == Layout::Home).for_each(|i| state.fresh[i] = first + 1);
        }
        self.told(tex, range, first == WRITTEN_FIRST, now);
    }

    /// The engine says how a part of a texture is used from here on: shaders write it, or not. `now`: the change is due (a list of ours is
    /// being recorded, and it is no target the part becomes, which binding it sees to).
    pub(crate) fn state(&mut self, tex: &Arc<Tex>, range: Range, written: bool, now: bool) {
        // (A barrier of its own: the part was used before.)
        if let Some(state) = self.states.get_mut(&tex.id) {
            let [mips, slices, _] = shape(tex);
            range.each(mips, slices).for_each(|i| state.fresh[i] = 0);
        }
        self.told(tex, range, written, now);
    }

    fn told(&mut self, tex: &Arc<Tex>, range: Range, written: bool, now: bool) {
        let to = if written && tex.written() { Layout::Written } else { Layout::Home };
        if to == Layout::Written && !tex.stored.load(std::sync::atomic::Ordering::Relaxed) {
            tex.stored.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        if to == Layout::Home && !self.states.contains_key(&tex.id) {
            return;
        }
        let [mips, slices, _] = shape(tex);
        let state = self.entry(tex);
        range.each(mips, slices).for_each(|i| state.want[i] = to);
        // (One that stays at home is as fresh as it was: a target is bound later.)
        let stays = to == Layout::Home && range.each(mips, slices).all(|i| state.fresh[i] != 0 && state.now[i] == Layout::Home);
        if now && !stays {
            Self::turn(&mut self.pending, &mut self.wait, self.states.get_mut(&tex.id).expect("just there"), range, |_| to);
        }
        if self.bound.iter().any(|b| b.tex.id == tex.id) {
            self.settled = false;
        }
    }

    /// What programs wrote before is seen by what comes: the engine says so.
    pub(crate) fn programs(&mut self) {
        self.wait = self.wait.and(Wait::of_the_engine());
    }

    /// A copy between textures of ours is done, and all of them are on their way back to what the engine said ([`Self::after_visit`]). That is a
    /// barrier behind the copy for each of them, and nothing else was written: no wait for everything is needed beside it.
    pub(crate) fn copied(&mut self) {
        if Wait::of_the_engine() == Wait::Everything {
            self.memory();
        }
    }

    /// The engine's next command waits for this, and for no more.
    pub(crate) fn as_said(&mut self, wait: super::waits::Wait) {
        self.said.add(wait);
    }

    /// What copies wrote before is seen by what comes.
    pub(crate) fn copies(&mut self) {
        self.wait = self.wait.and(Wait::Copies.of_copies());
    }

    /// What programs and copies wrote before is seen by what comes: all the engine means when it has its caches flushed. (Whoever writes otherwise, for
    /// structures or answers to queries, asks for [`Self::memory`] itself.)
    pub(crate) fn flushed(&mut self) {
        self.wait = self.wait.and(Wait::Both.of_copies());
    }

    /// What was written before is seen by what comes, whoever wrote it.
    pub(crate) fn memory(&mut self) {
        self.wait = Wait::Everything;
    }

    /// The next draw's targets. (Told again for every draw: nothing to do as long as they are the same and nothing moved them.)
    pub(crate) fn bind(&mut self, targets: &[Bound]) {
        let same = self.bound.len() == targets.len()
            && self.bound.iter().zip(targets).all(|(a, b)| a.tex.id == b.tex.id && a.range == b.range && a.layout == b.layout);
        if same && self.settled {
            return;
        }
        if !same {
            // What is no target any more goes back; what stays one keeps its layout.
            let before = std::mem::take(&mut self.bound);
            for b in before.iter().filter(|b| !targets.iter().any(|t| t.tex.id == b.tex.id && t.range == b.range)) {
                self.back(b);
            }
            self.bound = targets.to_vec();
        }
        for b in targets {
            self.entry(&b.tex);
            let state = self.states.get_mut(&b.tex.id).expect("just there");
            Self::turn(&mut self.pending, &mut self.wait, state, b.range, |_| b.layout);
        }
        self.settled = true;
    }

    /// Nothing is drawn into for now: targets go back to what the engine said of them.
    pub(crate) fn unbind(&mut self) {
        for b in std::mem::take(&mut self.bound) {
            self.back(&b);
        }
        self.settled = false;
    }

    fn back(&mut self, b: &Bound) {
        if let Some(state) = self.states.get_mut(&b.tex.id) {
            let want = state.want.clone();
            Self::turn(&mut self.pending, &mut self.wait, state, b.range, |i| want[i]);
        }
    }

    /// A command of ours (a copy) reads the part at home; [`Self::after_visit`] says that it is over.
    pub(crate) fn visit(&mut self, tex: &Arc<Tex>, range: Range) {
        if let Some(state) = self.states.get_mut(&tex.id) {
            Self::turn(&mut self.pending, &mut self.wait, state, range, |_| Layout::Home);
        }
    }

    /// Whether every part of it is laid out for programs to write.
    pub(crate) fn all_written(&self, tex: &Tex) -> bool {
        self.states.get(&tex.id).is_some_and(|s| s.now.iter().all(|&l| l == Layout::Written))
    }

    /// A dispatch writes the part. (What the engine said of it stays: that is where it goes when a target or a copy leaves it.)
    pub(crate) fn write(&mut self, tex: &Arc<Tex>, range: Range) {
        if tex.written() {
            let range = range.within(tex);
            self.entry(tex);
            Self::turn(&mut self.pending, &mut self.wait, self.states.get_mut(&tex.id).expect("just there"), range, |_| Layout::Written);
        }
    }

    /// The same for one that copies into the part.
    pub(crate) fn fill(&mut self, tex: &Arc<Tex>, range: Range) {
        self.entry(tex);
        Self::turn(&mut self.pending, &mut self.wait, self.states.get_mut(&tex.id).expect("just there"), range, |_| Layout::Filled);
    }

    /// A library gets the texture, whole, and gives it back as it was: [`Self::after_visit`].
    pub(crate) fn lend(&mut self, tex: &Arc<Tex>) {
        self.entry(tex);
        Self::turn(&mut self.pending, &mut self.wait, self.states.get_mut(&tex.id).expect("just there"), Range::whole(tex), |_| Layout::Lent);
    }

    /// What was at home for a command goes back to what the engine said.
    pub(crate) fn after_visit(&mut self, tex: &Arc<Tex>, range: Range) {
        if let Some(state) = self.states.get_mut(&tex.id) {
            let want = state.want.clone();
            Self::turn(&mut self.pending, &mut self.wait, state, range, |i| want[i]);
        }
        if self.bound.iter().any(|b| b.tex.id == tex.id) {
            self.settled = false;
        }
    }

    /// The list being recorded copies something into the texture.
    pub(crate) fn wrote(&mut self, tex: &Arc<Tex>) {
        if tex.in_place.is_some() {
            self.entry(tex).wrote = true;
        }
    }

    /// The textures the list may have written so far (since this was last asked) that the title's processor reads in place ([`Tex::in_place`]).
    pub(crate) fn written(&mut self) -> Vec<Arc<Tex>> {
        let read = |s: &mut State| (std::mem::take(&mut s.wrote) && s.tex.in_place.is_some()).then(|| s.tex.clone());
        self.states.values_mut().filter_map(read).collect()
    }

    /// A list begins: what the engine said of textures in this segment holds for it too.
    pub(crate) fn enter(&mut self) {
        self.wait = Wait::Everything;
        self.settled = false;
        debug_assert!(self.pending.changes.is_empty());
        for state in self.states.values_mut() {
            if state.want.iter().any(|w| *w != Layout::Home) {
                self.counts.entered += 1;
                let (whole, want) = (Range::whole(&state.tex), state.want.clone());
                Self::turn(&mut self.pending, &mut self.wait, state, whole, |i| want[i]);
            }
        }
    }

    /// A list ends: everything goes home. Its [`Self::written`].
    pub(crate) fn leave(&mut self) -> Vec<Arc<Tex>> {
        let written = self.written();
        self.bound.clear();
        self.settled = false;
        // (The next list waits for everything before its first call, [`Self::enter`]: twice is no better, and there are 70 lists in a frame. What goes home
        // is waited for by its own barrier. `LARP_PC_WAIT_ENDS=1`: as it was.)
        static ENDS: Live = Live::new("LARP_PC_WAIT_ENDS");
        self.wait = if ENDS.get() == Some(1) { Wait::Everything } else { Wait::Nothing };
        self.said.clear();
        for state in self.states.values_mut() {
            let whole = Range::whole(&state.tex);
            Self::turn(&mut self.pending, &mut self.wait, state, whole, |_| Layout::Home);
        }
        written
    }

    /// Nothing recorded in the list is worth running: it is as if it had not begun (nothing was sent, everything is at home).
    pub(crate) fn forget(&mut self) {
        self.pending = Pending::default();
        self.said.clear();
        self.wait = Wait::Nothing;
    }

    /// The textures that left home in this segment.
    pub(crate) fn seen(&self) -> Vec<Arc<Tex>> {
        self.states.values().filter(|s| s.left).map(|s| s.tex.clone()).collect()
    }

    /// A segment of the engine's ended (no list is open): it says anew what it wants of a texture from here on.
    pub(crate) fn segment(&mut self) {
        debug_assert!(self.states.values().all(|s| s.now.iter().all(|l| *l == Layout::Home)));
        self.states.clear();
    }

    /// Whether a texture is written by shaders as far as the engine said (for the log).
    #[cfg(test)]
    pub(super) fn layout(&self, tex: &Tex, subresource: usize) -> Layout {
        self.states.get(&tex.id).map_or(Layout::Home, |s| s.now[subresource])
    }

    /// For the list of a frame: the layouts of a view's part that are not the ones the card reads it in (or programs write it in).
    pub(crate) fn amiss(&self, tex: &Tex, part: &Part, unordered: bool) -> String {
        let [mips, slices, _] = shape(tex);
        let now = |i: usize| self.states.get(&tex.id).map_or(Layout::Home, |s| s.now[i]);
        let right = |l: Layout| if unordered { l == Layout::Written } else { matches!(l, Layout::Home | Layout::DepthRead) };
        let mut found: Vec<String> = Vec::new();
        for l in Range::of_part(part, part.plane).within(tex).each(mips, slices).map(now).filter(|&l| !right(l)) {
            let name = format!("{l:?}");
            if !found.contains(&name) {
                found.push(name);
            }
        }
        if found.is_empty() { String::new() } else { format!("!!AMISS[{}]", found.join(",")) }
    }

    /// Whether barriers wait for the next call.
    #[inline]
    pub(crate) fn waits(&self) -> bool {
        !self.pending.changes.is_empty() || self.wait != Wait::Nothing || !self.said.none()
    }

    /// Puts the barriers that wait into the list, in front of a command of our own: what the engine says waits for what does not speak of that.
    /// (Whether there were any.)
    pub(crate) fn emit(&mut self, list: &ID3D12GraphicsCommandList7) -> bool {
        if !self.said.none() {
            self.wait = Wait::Everything;
        }
        self.emit_said(list)
    }

    /// The same in front of a draw or a dispatch of the engine's: what waits is what it said.
    pub(crate) fn emit_said(&mut self, list: &ID3D12GraphicsCommandList7) -> bool {
        if !self.waits() {
            return false;
        }
        let changes = std::mem::take(&mut self.pending.changes);
        let mut starts = std::mem::take(&mut self.pending.before);
        starts.push(self.pending.batch);
        for (n, &from) in starts.iter().enumerate() {
            let of = &changes[from..starts.get(n + 1).copied().unwrap_or(changes.len())];
            // What hands texels to twins or back has the copy between two barriers: one side at home, the other to be filled, then where they go.
            let (mut before, mut after) = (Vec::with_capacity(of.len()), Vec::new());
            for c in of {
                if !c.hands_over() {
                    before.push(if c.fresh { barrier_of_fresh(c) } else { barrier(c.resource, c.from, c.to, c.range) });
                    continue;
                }
                match (c.from, c.to) {
                    (Layout::Written, to) => {
                        before.extend(c.of_twins(Layout::Written, Layout::Home));
                        before.push(barrier(c.resource, Layout::Home, Layout::Filled, c.range));
                        if to != Layout::Filled {
                            after.push(barrier(c.resource, Layout::Filled, to, c.range));
                        }
                    }
                    (from, _) => {
                        if from != Layout::Home {
                            before.push(barrier(c.resource, from, Layout::Home, c.range));
                        }
                        before.extend(c.of_twins(Layout::Home, Layout::Filled));
                        after.extend(c.of_twins(Layout::Filled, Layout::Written));
                    }
                }
            }
            let hands = of.iter().filter(|c| c.hands_over()).count() as u64;
            let wait = if hands != 0 { Wait::Everything } else if n == 0 { self.wait } else { Wait::Nothing };
            count(wait, of);
            if super::listing::on() {
                let layouts: Vec<String> = of.iter().map(|c| format!("{:?}>{:?}{}", c.from, c.to, if c.fresh { "*" } else { "" })).collect();
                self.last.push_str(&format!(" WAIT {wait:?} [{}]", layouts.join(" ")));
            }
            // (Before the first of them all that was said is waited for, and nothing runs between them.)
            let said = if n == 0 { std::mem::take(&mut self.said) } else { Waits::default() };
            self.counts.emitted += u64::from(put_as_said(list, wait, &said, &before));
            if hands != 0 {
                of.iter().filter(|c| c.hands_over()).for_each(|c| hand_over(list, c));
                self.counts.handed += hands;
                self.counts.emitted += u64::from(put(list, Wait::Everything, &after));
            }
        }
        self.counts.textures += changes.len() as u64;
        self.wait = Wait::Nothing;
        self.pending.batch = 0;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::testgpu::Gpu;
    use crate::render::textures::{DEPTH, Shape, TARGET, Textures, UNORDERED};

    fn texture(textures: &Textures, mips: u32, slices: u32, format: u32, flags: u32) -> Arc<Tex> {
        Arc::new(textures.make(Shape { dimension: 3, width: 64, height: 64, depth: slices, mips, format, samples: 1, flags }).expect("a texture"))
    }

    #[test]
    fn the_engines_short_ranges_and_barriers_name_the_same_parts() {
        let Some(gpu) = Gpu::get() else { return };
        let textures = Textures::new(&gpu.device).expect("textures");
        let t = texture(&textures, 5, 3, 28, TARGET);
        let r = |mips, slices, planes| Range { mips, slices, planes };
        assert_eq!(Range::of_engine([0xffff, 0xffff, 0xffff], &t), r([0, 5], [0, 3], [0, 1]));
        // Level 2 to 3 of slice 1.
        assert_eq!(Range::of_engine([2 | 1 << 5, 2 | 1 << 5, 0x5003], &t), r([2, 2], [1, 1], [0, 1]));
        assert_eq!(Range::of_barrier([2, 2, 1, 1, 0, 1], &t), r([2, 2], [1, 1], [0, 1]));
        assert_eq!(Range::of_barrier([u32::MAX, 0, 0, 0, 0, 0], &t), Range::whole(&t));
        assert_eq!(Range::of_barrier([7, 0, 0, 0, 0, 0], &t), r([2, 1], [1, 1], [0, 1]));
        // Past the end: what there is of it.
        assert_eq!(Range::of_barrier([4, 9, 2, 9, 0, 9], &t), r([4, 1], [2, 1], [0, 1]));
        assert_eq!(r([1, 2], [1, 2], [0, 1]).each(5, 3).collect::<Vec<_>>(), [6, 7, 11, 12]);
    }

    /// A program that runs long and writes, one that adds up what is there, and a signature for both: two buffers and a number.
    fn writer_and_reader(gpu: &Gpu) -> Option<[(ID3D12RootSignature, ID3D12PipelineState); 2]> {
        let head = "#define S \"UAV(u0), UAV(u1), RootConstants(num32BitConstants=2, b0)\"\nRWByteAddressBuffer a : register(u0); RWByteAddressBuffer b : register(u1); cbuffer c : register(b0) { uint n; uint more; };";
        let writes = format!("{head} [RootSignature(S)] [numthreads(64, 1, 1)] void main(uint i : SV_DispatchThreadID) {{ uint v = i; [loop] for (uint k = 0; k < more; k++) v = v * 1664525 + 1013904223; a.Store(4 * i, n + (v == 12345678 && more == 7777777 ? 1 : 0)); if (i < 3) b.Store(4 * i, i == 0 ? n : 1); }}");
        let reads = format!("{head} [RootSignature(S)] [numthreads(64, 1, 1)] void main(uint i : SV_DispatchThreadID) {{ uint v = a.Load(4 * (i % 65536)); if (v != n) {{ uint was; b.InterlockedAdd(16, 1, was); }} uint all; b.InterlockedAdd(20, 1, all); }}");
        let make = |source: &str| {
            let code = crate::render::pipelines::tests::compiled("cs_6_6", source)?;
            // SAFETY: plain creations from code that lives for the calls.
            unsafe {
                let root: ID3D12RootSignature = gpu.device.CreateRootSignature(0, &code).expect("a signature in the program");
                let mut desc = D3D12_COMPUTE_PIPELINE_STATE_DESC {
                    pRootSignature: std::mem::ManuallyDrop::new(Some(root.clone())),
                    CS: D3D12_SHADER_BYTECODE { pShaderBytecode: code.as_ptr().cast(), BytecodeLength: code.len() },
                    ..Default::default()
                };
                let pso = gpu.device.CreateComputePipelineState(&desc).expect("a pipeline");
                std::mem::ManuallyDrop::drop(&mut desc.pRootSignature);
                Some((root, pso))
            }
        };
        Some([make(&writes)?, make(&reads)?])
    }

    /// With the wait for programs' writes alone who comes next finds them: a program that reads them, and the card where it takes numbers of groups.
    #[test]
    fn what_programs_wrote_is_there_for_who_comes_next() {
        let Some(gpu) = Gpu::get() else { return };
        let Some([writer, reader]) = writer_and_reader(&gpu) else { return };
        let of = |bytes| crate::render::testgpu::committed(&gpu.device, D3D12_HEAP_TYPE_DEFAULT, bytes, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS);
        let (a, b) = (of(4 << 16), of(256));
        let argument = D3D12_INDIRECT_ARGUMENT_DESC { Type: D3D12_INDIRECT_ARGUMENT_TYPE_DISPATCH, ..Default::default() };
        let desc = D3D12_COMMAND_SIGNATURE_DESC { ByteStride: 12, NumArgumentDescs: 1, pArgumentDescs: &argument, NodeMask: 0 };
        let mut indirect: Option<ID3D12CommandSignature> = None;
        // SAFETY: a plain creation.
        unsafe { gpu.device.CreateCommandSignature(&desc, None, &mut indirect) }.expect("a command signature");
        let indirect = indirect.expect("a command signature");
        let mut groups = 0;
        for round in 0..8u32 {
            // SAFETY: an open list, buffers that outlive it.
            gpu.run(|l| unsafe {
                for n in (1..=40).map(|n| n + round * 40) {
                    let set = |of: &(ID3D12RootSignature, ID3D12PipelineState), more: u32| {
                        l.SetComputeRootSignature(&of.0);
                        l.SetPipelineState(&of.1);
                        l.SetComputeRootUnorderedAccessView(0, a.GetGPUVirtualAddress());
                        l.SetComputeRootUnorderedAccessView(1, b.GetGPUVirtualAddress());
                        l.SetComputeRoot32BitConstants(2, 2, [n, more].as_ptr().cast(), 0);
                    };
                    set(&writer, 400);
                    l.Dispatch(1024, 1, 1);
                    put(l, Wait::Programs, &[]);
                    set(&reader, 0);
                    l.ExecuteIndirect(&indirect, 1, &b, 0, None, 0);
                    put(l, Wait::Programs, &[]);
                    l.Dispatch(1024, 1, 1);
                    put(l, Wait::Programs, &[]);
                }
            });
            groups += (1..=40).map(|n| n + round * 40).sum::<u32>() + 40 * 1024;
        }
        let said: Vec<u32> = gpu.read_buffer(&b, 16, 8).chunks(4).map(|w| u32::from_le_bytes(w.try_into().unwrap())).collect();
        assert_eq!(said, [0, 64 * groups], "old numbers read, and how many looked");
        assert_eq!(gpu.complaints(), Vec::<String>::new());
    }

    /// The same for copies, and for textures that programs write and read in turn: whoever comes next finds what was written, and nobody writes over what is
    /// still being read. (A driver that does not wait shows here, not in the times: the numbers without any wait say that this test would see it.)
    #[test]
    fn what_copies_and_programs_wrote_is_there_with_the_light_waits() {
        let Some(gpu) = Gpu::get() else { return };
        let Some([writer, reader]) = writer_and_reader(&gpu) else { return };
        let of = |bytes| crate::render::testgpu::committed(&gpu.device, D3D12_HEAP_TYPE_DEFAULT, bytes, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS);
        let old = |b: &ID3D12Resource| u32::from_le_bytes(gpu.read_buffer(b, 16, 4).try_into().unwrap());
        let copies = |wait: Wait| {
            let (a, b, c) = (of(4 << 16), of(256), of(4 << 16));
            for round in 0..8u32 {
                // SAFETY: an open list, buffers that outlive it.
                gpu.run(|l| unsafe {
                    for n in (1..=40).map(|n| n + round * 40) {
                        let run = |of: &(ID3D12RootSignature, ID3D12PipelineState), from: &ID3D12Resource, more: u32| {
                            l.SetComputeRootSignature(&of.0);
                            l.SetPipelineState(&of.1);
                            l.SetComputeRootUnorderedAccessView(0, from.GetGPUVirtualAddress());
                            l.SetComputeRootUnorderedAccessView(1, b.GetGPUVirtualAddress());
                            l.SetComputeRoot32BitConstants(2, 2, [n, more].as_ptr().cast(), 0);
                            l.Dispatch(1024, 1, 1);
                        };
                        run(&writer, &a, 100);
                        put(l, Wait::Programs, &[]);
                        l.CopyBufferRegion(&c, 0, &a, 0, 4 << 16);
                        put(l, wait, &[]);
                        run(&reader, &c, 0);
                        put(l, Wait::Both, &[]);
                    }
                });
            }
            old(&b)
        };
        assert_eq!([Wait::Copies, Wait::Both].map(copies), [0, 0], "old numbers read behind copies");

        let head = "#define S \"DescriptorTable(UAV(u0)), UAV(u1), RootConstants(num32BitConstants=2, b0), DescriptorTable(SRV(t0, flags = DATA_VOLATILE))\"\nRWTexture2D<uint> to : register(u0); Texture2D<uint> from : register(t0); RWByteAddressBuffer b : register(u1); cbuffer c : register(b0) { uint n; uint more; };";
        let make = |body: &str| {
            let source = format!("{head} [RootSignature(S)] [numthreads(8, 8, 1)] void main(uint2 p : SV_DispatchThreadID) {{ uint v = p.x; [loop] for (uint k = 0; k < more; k++) v = v * 1664525 + 1013904223; {body} }}");
            let code = crate::render::pipelines::tests::compiled("cs_6_6", &source)?;
            // SAFETY: plain creations from code that lives for the calls.
            unsafe {
                let root: ID3D12RootSignature = gpu.device.CreateRootSignature(0, &code).expect("a signature in the program");
                let mut desc = D3D12_COMPUTE_PIPELINE_STATE_DESC {
                    pRootSignature: std::mem::ManuallyDrop::new(Some(root.clone())),
                    CS: D3D12_SHADER_BYTECODE { pShaderBytecode: code.as_ptr().cast(), BytecodeLength: code.len() },
                    ..Default::default()
                };
                let pso = gpu.device.CreateComputePipelineState::<ID3D12PipelineState>(&desc).expect("a pipeline");
                std::mem::ManuallyDrop::drop(&mut desc.pRootSignature);
                Some((root, pso))
            }
        };
        let (Some(writes), Some(reads)) = (make("to[p] = v == 1 && more > 99999 ? 0 : n;"), make("uint was; if (from[1023 - p] != (v == 1 && more > 99999 ? 0 : n)) b.InterlockedAdd(16, 1, was);")) else { return };
        let textures = Textures::new(&gpu.device).expect("textures");
        let tex = textures.make(Shape { dimension: 3, width: 1024, height: 1024, depth: 1, mips: 1, format: 42, samples: 1, flags: UNORDERED }).expect("a texture");
        let raw = windows::core::Interface::as_raw(&tex.resource) as usize;
        // (`slow`: how long the writer and the reader take before they come to the texture.)
        let trap = |from, to| {
            let mut b = barrier(raw, from, to, None);
            let side = if from == Layout::Written { &mut b.SyncBefore } else { &mut b.SyncAfter };
            *side = D3D12_BARRIER_SYNC(D3D12_BARRIER_SYNC_ALL_SHADING.0 | D3D12_BARRIER_SYNC_CLEAR_UNORDERED_ACCESS_VIEW.0);
            b
        };
        let ours = |from, to| barrier(raw, from, to, None);
        type Way<'a> = Option<&'a dyn Fn(Layout, Layout) -> D3D12_TEXTURE_BARRIER>;
        let turns = |way: Way, slow: [u32; 2]| {
            let b = of(256);
            // SAFETY: plain creations; an open list, and everything in it outlives it.
            unsafe {
                let desc = D3D12_DESCRIPTOR_HEAP_DESC { Type: D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV, NumDescriptors: 2, Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE, NodeMask: 0 };
                let heap: ID3D12DescriptorHeap = gpu.device.CreateDescriptorHeap(&desc).expect("a heap");
                let (mut at, step) = (heap.GetCPUDescriptorHandleForHeapStart(), gpu.device.GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV));
                gpu.device.CreateUnorderedAccessView(&tex.resource, None, None, at);
                at.ptr += step as usize;
                gpu.device.CreateShaderResourceView(&tex.resource, None, at);
                for round in 0..8u32 {
                    gpu.run(|l| {
                        l.SetDescriptorHeaps(&[Some(heap.clone())]);
                        for n in (1..=40).map(|n| n + round * 40) {
                            let run = |of: &(ID3D12RootSignature, ID3D12PipelineState), which: u32, more: u32| {
                                l.SetComputeRootSignature(&of.0);
                                l.SetPipelineState(&of.1);
                                let table = D3D12_GPU_DESCRIPTOR_HANDLE { ptr: heap.GetGPUDescriptorHandleForHeapStart().ptr + u64::from(which * step) };
                                l.SetComputeRootDescriptorTable(3 * which, table);
                                l.SetComputeRootUnorderedAccessView(1, b.GetGPUVirtualAddress());
                                l.SetComputeRoot32BitConstants(2, 2, [n, more].as_ptr().cast(), 0);
                                l.Dispatch(128, 128, 1);
                            };
                            if let Some(way) = way {
                                put(l, Wait::Nothing, &[way(Layout::Home, Layout::Written)]);
                            }
                            run(&writes, 0, slow[0]);
                            if let Some(way) = way {
                                put(l, Wait::Nothing, &[way(Layout::Written, Layout::Home)]);
                            }
                            run(&reads, 1, slow[1]);
                        }
                        // (The next list's first call waits for all of this one.)
                        put(l, Wait::Everything, &[]);
                    });
                }
            }
            old(&b)
        };
        assert_eq!([turns(Some(&ours), [400, 0]), turns(Some(&ours), [0, 400])], [0, 0], "old texels read, and new ones too early");
        let said = gpu.complaints();
        println!("without a wait: {} old numbers behind copies, {} old texels, {} new ones too early", copies(Wait::Nothing), turns(None, [400, 0]), turns(None, [0, 400]));
        println!("with clears named beside shading: {} and {}", turns(Some(&trap), [400, 0]), turns(Some(&trap), [0, 400]));
        assert_eq!(said, Vec::<String>::new());
    }

    /// Pictures packed one after the other into the same small texture, and each copied from there into its place of a compressed one, as the engine makes
    /// the pages of its ground: every place has the picture it was given, none a part of the next.
    #[test]
    fn what_was_copied_out_is_written_anew_only_behind_the_copy() {
        const ACROSS: u32 = 4;
        const SMALL: u32 = 256;
        let Some(gpu) = Gpu::get() else { return };
        let source = "#define S \"DescriptorTable(UAV(u0)), RootConstants(num32BitConstants=2, b0)\"\nRWTexture2D<uint2> to : register(u0); cbuffer c : register(b0) { uint n; uint more; }; [RootSignature(S)] [numthreads(8, 8, 1)] void main(uint2 p : SV_DispatchThreadID) { uint v = p.x; [loop] for (uint k = 0; k < more; k++) v = v * 1664525 + 1013904223; to[p] = v == 1 && more > 99999 ? 0 : n; }";
        let Some(code) = crate::render::pipelines::tests::compiled("cs_6_6", source) else { return };
        let textures = Textures::new(&gpu.device).expect("textures");
        let make = |size, format, flags| Arc::new(textures.make(Shape { dimension: 3, width: u64::from(size), height: size, depth: 1, mips: 1, format, samples: 1, flags }).expect("a texture"));
        let (small, big) = (make(SMALL, 17, UNORDERED), make(4 * SMALL * ACROSS, 71, 0));
        let row = 8 * SMALL * ACROSS;
        let rows = crate::render::testgpu::committed(&gpu.device, D3D12_HEAP_TYPE_DEFAULT, u64::from(row * SMALL * ACROSS), D3D12_RESOURCE_FLAG_NONE);
        let part = |of: &ID3D12Resource| D3D12_TEXTURE_COPY_LOCATION {
            // SAFETY: borrowed for the call; the texture outlives it.
            pResource: unsafe { std::mem::transmute_copy(of) },
            Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
            Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: 0 },
        };
        let mut t = Tracker::default();
        let (mut wrong, mut n) = (0, 0u32);
        // SAFETY: plain creations; open lists, and everything in them outlives them.
        unsafe {
            let root: ID3D12RootSignature = gpu.device.CreateRootSignature(0, &code).expect("a signature in the program");
            let mut desc = D3D12_COMPUTE_PIPELINE_STATE_DESC {
                pRootSignature: std::mem::ManuallyDrop::new(Some(root.clone())),
                CS: D3D12_SHADER_BYTECODE { pShaderBytecode: code.as_ptr().cast(), BytecodeLength: code.len() },
                ..Default::default()
            };
            let pso: ID3D12PipelineState = gpu.device.CreateComputePipelineState(&desc).expect("a pipeline");
            std::mem::ManuallyDrop::drop(&mut desc.pRootSignature);
            let desc = D3D12_DESCRIPTOR_HEAP_DESC { Type: D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV, NumDescriptors: 1, Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE, NodeMask: 0 };
            let heap: ID3D12DescriptorHeap = gpu.device.CreateDescriptorHeap(&desc).expect("a heap");
            gpu.device.CreateUnorderedAccessView(&small.resource, None, None, heap.GetCPUDescriptorHandleForHeapStart());
            for more in [0, 0, 20, 400] {
                let first = n;
                gpu.run(|l| {
                    t.enter();
                    l.SetDescriptorHeaps(&[Some(heap.clone())]);
                    for place in 0..ACROSS * ACROSS {
                        n += 1;
                        t.state(&small, Range::whole(&small), true, true);
                        t.emit(l);
                        l.SetComputeRootSignature(&root);
                        l.SetPipelineState(&pso);
                        l.SetComputeRootDescriptorTable(0, heap.GetGPUDescriptorHandleForHeapStart());
                        l.SetComputeRoot32BitConstants(1, 2, [n, more].as_ptr().cast(), 0);
                        l.Dispatch(SMALL / 8, SMALL / 8, 1);
                        // (As `Recorder::texels` does it.)
                        t.programs();
                        t.state(&small, Range::whole(&small), false, true);
                        t.visit(&small, Range::whole(&small));
                        t.fill(&big, Range::whole(&big));
                        t.emit(l);
                        l.CopyTextureRegion(&part(&big.resource), 4 * SMALL * (place % ACROSS), 4 * SMALL * (place / ACROSS), 0, &part(&small.resource), None);
                        t.after_visit(&big, Range::whole(&big));
                        t.after_visit(&small, Range::whole(&small));
                        t.copied();
                    }
                    t.leave();
                    t.emit(l);
                    put(l, Wait::Everything, &[]);
                    let footprint = D3D12_SUBRESOURCE_FOOTPRINT { Format: windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT(71), Width: 4 * SMALL * ACROSS, Height: 4 * SMALL * ACROSS, Depth: 1, RowPitch: row };
                    let to = D3D12_TEXTURE_COPY_LOCATION {
                        Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
                        Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { PlacedFootprint: D3D12_PLACED_SUBRESOURCE_FOOTPRINT { Offset: 0, Footprint: footprint } },
                        ..part(&rows)
                    };
                    l.CopyTextureRegion(&to, 0, 0, 0, &part(&big.resource), None);
                });
                let all = gpu.read_buffer(&rows, 0, u64::from(row * SMALL * ACROSS));
                wrong += (0u32..).zip(all.as_chunks::<8>().0).filter(|&(i, block)| {
                    let (x, y) = (i % (SMALL * ACROSS), i / (SMALL * ACROSS));
                    let its = (first + 1 + x / SMALL + ACROSS * (y / SMALL)).to_le_bytes();
                    block[..4] != its || block[4..] != its
                }).count();
            }
        }
        assert_eq!(wrong, 0, "blocks of another picture");
        assert_eq!(gpu.complaints(), Vec::<String>::new());
    }

    /// Times for people: the kinds of wait behind dispatches that take long and that do not, alone and with a texture that changes its layout.
    #[test]
    #[ignore = "a measurement"]
    fn what_waits_cost() {
        const EACH: u32 = 400;
        let Some(gpu) = Gpu::get() else { return };
        let Some([writer, _]) = writer_and_reader(&gpu) else { return };
        let of = |bytes| crate::render::testgpu::committed(&gpu.device, D3D12_HEAP_TYPE_DEFAULT, bytes, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS);
        let (a, b, times) = (of(4 << 16), of(256), of(256));
        let textures = Textures::new(&gpu.device).expect("textures");
        let big = |format, flags| textures.make(Shape { dimension: 3, width: 1280, height: 720, depth: 1, mips: 1, format, samples: 1, flags }).expect("a texture");
        let (written, target, depth) = (big(10, TARGET | UNORDERED), big(28, TARGET), big(40, DEPTH));
        let raw = |t: &Tex| windows::core::Interface::as_raw(&t.resource) as usize;
        let mut queries: Option<ID3D12QueryHeap> = None;
        // SAFETY: a plain creation, and a plain query.
        let rate = unsafe {
            gpu.device.CreateQueryHeap(&D3D12_QUERY_HEAP_DESC { Type: D3D12_QUERY_HEAP_TYPE_TIMESTAMP, Count: 2, NodeMask: 0 }, &mut queries).unwrap();
            gpu.queue.GetTimestampFrequency().unwrap() as f64
        };
        let queries = queries.unwrap();
        println!("us for a dispatch and what is behind it: nothing, a wait for programs, for everything");
        for (what, groups, more) in [("one group", 1, 1), ("64 groups", 64, 20), ("1024 groups", 1024, 100), ("1024 long ones", 1024, 1000)] {
            for (name, change) in [("alone", None), ("home, written", Some((raw(&written), Layout::Written))), ("home, target", Some((raw(&target), Layout::Target))), ("home, depth", Some((raw(&depth), Layout::Depth)))] {
                let us = [Wait::Nothing, Wait::Programs, Wait::Everything].map(|wait| {
                    let least = (0..5).map(|_| {
                        // SAFETY: an open list, buffers and textures that outlive it.
                        gpu.run(|l| unsafe {
                            l.SetComputeRootSignature(&writer.0);
                            l.SetPipelineState(&writer.1);
                            l.SetComputeRootUnorderedAccessView(0, a.GetGPUVirtualAddress());
                            l.SetComputeRootUnorderedAccessView(1, b.GetGPUVirtualAddress());
                            l.SetComputeRoot32BitConstants(2, 2, [1u32, more].as_ptr().cast(), 0);
                            put(l, Wait::Everything, &[]);
                            l.EndQuery(&queries, D3D12_QUERY_TYPE_TIMESTAMP, 0);
                            for n in 0..EACH {
                                l.Dispatch(groups, 1, 1);
                                let there = change.map(|(t, to)| if n % 2 == 0 { barrier(t, Layout::Home, to, None) } else { barrier(t, to, Layout::Home, None) });
                                put(l, wait, there.as_slice());
                            }
                            put(l, Wait::Everything, &[]);
                            l.EndQuery(&queries, D3D12_QUERY_TYPE_TIMESTAMP, 1);
                            l.ResolveQueryData(&queries, D3D12_QUERY_TYPE_TIMESTAMP, 0, 2, &times, 0);
                        });
                        let t: Vec<u64> = gpu.read_buffer(&times, 0, 16).chunks(8).map(|b| u64::from_le_bytes(b.try_into().unwrap())).collect();
                        (t[1] - t[0]) as f64 / rate * 1e6 / f64::from(EACH)
                    });
                    least.fold(f64::MAX, f64::min)
                });
                println!("{what:>15}, {name:14} {:7.2} {:7.2} {:7.2}", us[0], us[1], us[2]);
            }
        }
    }

    /// Goes through what a frame does to textures; the debug layer checks every barrier against the ones before it.
    #[test]
    fn a_wait_between_draws_is_one_the_card_takes() {
        let Some(gpu) = Gpu::get() else { return };
        let of = |heap| crate::render::testgpu::committed(&gpu.device, heap, 256, D3D12_RESOURCE_FLAG_NONE);
        let (from, to) = (of(D3D12_HEAP_TYPE_UPLOAD), of(D3D12_HEAP_TYPE_READBACK));
        // SAFETY: an open list, buffers that outlive it. (Something has to be done around the waits, or the debug layer finds them useless.)
        gpu.run(|l| unsafe {
            l.CopyBufferRegion(&to, 0, &from, 0, 128);
            after_the_draws(l);
            after_the_draws(l);
            l.CopyBufferRegion(&to, 128, &from, 128, 128);
        });
        assert_eq!(gpu.complaints(), Vec::<String>::new());
    }

    /// A first use waits for nothing, and only a first use: what was read, copied or said otherwise before it waits as ever. The debug layer takes each.
    #[test]
    fn only_what_nobody_touched_waits_for_nothing() {
        const TARGET_FIRST: u8 = 2;
        let Some(gpu) = Gpu::get() else { return };
        let textures = Textures::new(&gpu.device).expect("textures");
        let make = |flags| texture(&textures, 3, 1, 10, flags);
        let (fresh, read, copied, said, target) = (make(UNORDERED), make(UNORDERED), make(UNORDERED), make(UNORDERED), make(TARGET));
        // (No other test looks at these.)
        super::fresh();
        let mut t = Tracker::default();
        let whole = Range::whole(&fresh);
        let mask = 1 << WRITTEN_FIRST | 1 << TARGET_FIRST;
        assert_eq!(super::fresh() & mask, mask, "to be run with LARP_PC_FRESH={mask}");
        t.first(&fresh, whole, WRITTEN_FIRST, true);
        // Its first use was another one, and then the engine says that it is written.
        t.first(&read, whole, 1, true);
        t.state(&read, whole, true, true);
        // A copy reads it before a target is made of it.
        t.first(&copied, whole, TARGET_FIRST, true);
        t.visit(&copied, whole);
        t.write(&copied, whole);
        t.first(&said, whole, TARGET_FIRST, true);
        t.state(&said, whole, false, true);
        t.write(&said, whole);
        // One level of a target.
        let level = Range { mips: [1, 1], ..Range::whole(&target) };
        t.first(&target, Range::whole(&target), TARGET_FIRST, true);
        t.bind(&[Bound { tex: target.clone(), range: level, layout: Layout::Target }]);
        let raw = |t: &Tex| windows::core::Interface::as_raw(&t.resource) as usize;
        let of = |t: &Tracker, tex: &Tex| t.pending.changes.iter().filter(|c| c.resource == raw(tex)).map(|c| (c.to, c.fresh)).collect::<Vec<_>>();
        assert_eq!(of(&t, &fresh), [(Layout::Written, true)]);
        assert_eq!([of(&t, &read), of(&t, &copied), of(&t, &said)], [const { [(Layout::Written, false)] }; 3].map(|a| a.to_vec()));
        assert_eq!(of(&t, &target), [(Layout::Target, true)]);
        gpu.run(|l| {
            t.emit(l);
            // Back, and away again: touched now.
            t.state(&fresh, whole, false, true);
            t.emit(l);
            t.state(&fresh, whole, true, true);
            assert!(of(&t, &fresh).iter().all(|c| !c.1));
            t.emit(l);
            _ = t.leave();
            t.emit(l);
        });
        assert_eq!(gpu.complaints(), Vec::<String>::new());
    }

    /// What it is good for (a measurement): programs that each write a texture of their own, one behind the other or side by side.
    #[test]
    fn what_first_uses_cost() {
        const EACH: usize = 60;
        let Some(gpu) = Gpu::get() else { return };
        let Some([writer, _]) = writer_and_reader(&gpu) else { return };
        let textures = Textures::new(&gpu.device).expect("textures");
        let of = |bytes| crate::render::testgpu::committed(&gpu.device, D3D12_HEAP_TYPE_DEFAULT, bytes, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS);
        let (a, b, times) = (of(4 << 16), of(256), of(256));
        let all: Vec<_> = (0..EACH).map(|_| texture(&textures, 1, 1, 10, UNORDERED)).collect();
        let mut queries: Option<ID3D12QueryHeap> = None;
        // SAFETY: a plain creation, and a plain query.
        let rate = unsafe {
            gpu.device.CreateQueryHeap(&D3D12_QUERY_HEAP_DESC { Type: D3D12_QUERY_HEAP_TYPE_TIMESTAMP, Count: 2, NodeMask: 0 }, &mut queries).unwrap();
            gpu.queue.GetTimestampFrequency().unwrap() as f64
        };
        let queries = queries.unwrap();
        for (what, groups, more) in [("one group", 1, 1), ("32 groups", 32, 400), ("1024 groups", 1024, 100)] {
            let us = [false, true].map(|fresh| {
                let one = || {
                    // SAFETY: an open list, buffers and textures that outlive it.
                    gpu.run(|l| unsafe {
                        l.SetComputeRootSignature(&writer.0);
                        l.SetPipelineState(&writer.1);
                        l.SetComputeRootUnorderedAccessView(0, a.GetGPUVirtualAddress());
                        l.SetComputeRootUnorderedAccessView(1, b.GetGPUVirtualAddress());
                        l.SetComputeRoot32BitConstants(2, 2, [1u32, more].as_ptr().cast(), 0);
                        put(l, Wait::Everything, &[]);
                        l.EndQuery(&queries, D3D12_QUERY_TYPE_TIMESTAMP, 0);
                        for t in &all {
                            let resource = windows::core::Interface::as_raw(&t.resource) as usize;
                            let c = Change { resource, twins: [0; 2], of: [1, 1], from: Layout::Home, to: Layout::Written, range: None, fresh };
                            put(l, Wait::Nothing, &[if fresh { barrier_of_fresh(&c) } else { barrier(resource, c.from, c.to, None) }]);
                            l.Dispatch(groups, 1, 1);
                        }
                        put(l, Wait::Everything, &[]);
                        l.EndQuery(&queries, D3D12_QUERY_TYPE_TIMESTAMP, 1);
                        let back: Vec<_> = all.iter().map(|t| barrier(windows::core::Interface::as_raw(&t.resource) as usize, Layout::Written, Layout::Home, None)).collect();
                        put(l, Wait::Nothing, &back);
                        l.ResolveQueryData(&queries, D3D12_QUERY_TYPE_TIMESTAMP, 0, 2, &times, 0);
                    });
                    let t: Vec<u64> = gpu.read_buffer(&times, 0, 16).chunks(8).map(|b| u64::from_le_bytes(b.try_into().unwrap())).collect();
                    (t[1] - t[0]) as f64 / rate * 1e6 / EACH as f64
                };
                (0..5).map(|_| one()).fold(f64::MAX, f64::min)
            });
            println!("{what:>12}: {:.2} us each behind one another, {:.2} side by side", us[0], us[1]);
        }
        assert_eq!(gpu.complaints(), Vec::<String>::new());
    }

    #[test]
    fn textures_leave_home_and_come_back_with_barriers_the_card_takes() {
        let Some(gpu) = Gpu::get() else { return };
        let textures = Textures::new(&gpu.device).expect("textures");
        let colour = texture(&textures, 4, 2, 28, TARGET | UNORDERED);
        let other = texture(&textures, 1, 1, 10, TARGET);
        let depth = texture(&textures, 1, 1, 45, DEPTH);
        let mut t = Tracker::default();
        let target = |tex: &Arc<Tex>, range, layout| Bound { tex: tex.clone(), range, layout };
        let level = |m| Range { mips: [m, 1], slices: [0, 1], planes: [0, 1] };
        let work = crate::render::testgpu::committed(&gpu.device, D3D12_HEAP_TYPE_DEFAULT, 256, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS);
        // (The second time level 3 is written already, so its neighbours change one by one, and level 2 in the barrier that waits for it.)
        for calls in [4, 2] {
            t.enter();
            gpu.run(|l| {
                // (A list of barriers alone is something the debug layer remarks on.)
                // SAFETY: a buffer of ours that outlives the run.
                unsafe { l.WriteBufferImmediate(1, &D3D12_WRITEBUFFERIMMEDIATE_PARAMETER { Dest: work.GetGPUVirtualAddress(), Value: 1 }, None) };
                // Shaders write two levels, one is then drawn into and back.
                t.state(&colour, Range { mips: [1, 2], slices: [0, 2], planes: [0, 1] }, true, true);
                t.emit(l);
                assert_eq!((t.layout(&colour, 0), t.layout(&colour, 1), t.layout(&colour, 6)), (Layout::Home, Layout::Written, Layout::Written));
                let planes = |p| Range { mips: [0, 1], slices: [0, 1], planes: [p, 1] };
                let first = [target(&colour, level(1), Layout::Target), target(&depth, planes(0), Layout::DepthRead), target(&depth, planes(1), Layout::Depth)];
                t.bind(&first);
                t.emit(l);
                let before = t.counts.textures;
                t.bind(&first);
                t.emit(l);
                assert_eq!((t.counts.textures, t.layout(&colour, 1)), (before, Layout::Target), "the same targets again cost nothing");
                // The engine reads the level while it is still bound; the next draw takes it back.
                t.state(&colour, level(1), false, true);
                t.emit(l);
                assert_eq!(t.layout(&colour, 1), Layout::Home);
                t.bind(&first);
                t.emit(l);
                assert_eq!(t.layout(&colour, 1), Layout::Target);
                // Another target: the first goes to what was said last, depth stays.
                t.bind(&[target(&other, Range::whole(&other), Layout::Target), first[1].clone(), first[2].clone()]);
                t.emit(l);
                assert_eq!((t.layout(&colour, 1), t.layout(&colour, 2), t.layout(&depth, 0)), (Layout::Home, Layout::Written, Layout::DepthRead));
                t.unbind();
                t.emit(l);
                assert_eq!((t.layout(&other, 0), t.layout(&depth, 1)), (Layout::Home, Layout::Home));
                // Changed twice before a command: one barrier where it is the same part, two calls where it is not.
                let before = (t.counts.emitted, t.counts.textures);
                t.state(&colour, level(2), false, true);
                t.bind(&[target(&colour, level(2), Layout::Target)]);
                t.emit(l);
                assert_eq!((t.counts.emitted - before.0, t.counts.textures - before.1), (1, 1));
                t.unbind();
                t.state(&colour, Range { mips: [1, 3], slices: [0, 1], planes: [0, 1] }, true, true);
                t.visit(&colour, level(2));
                t.emit(l);
                assert_eq!((t.counts.emitted - before.0, t.layout(&colour, 2), t.layout(&colour, 3)), (calls, Layout::Home, Layout::Written));
                t.after_visit(&colour, level(2));
                t.emit(l);
                assert_eq!(t.layout(&colour, 2), Layout::Written);
                t.leave();
                t.emit(l);
            });
            assert!((0..8).all(|i| t.layout(&colour, i) == Layout::Home), "everything is home at the end of a list");
        }
        // The second list began with what shaders write; a new segment does not.
        assert_eq!(t.counts.entered, 1);
        t.segment();
        t.enter();
        assert!(t.pending.changes.is_empty() && t.wait == Wait::Everything);
        // Without a list only the wish is noted.
        t.state(&colour, level(3), true, false);
        assert!(t.pending.changes.is_empty());
        t.enter();
        assert_eq!(t.pending.changes.len(), 1);
        let said = gpu.complaints();
        assert!(said.is_empty(), "{}", said.join(" | "));
    }

    /// The card has no depth texture that shaders write: the texels go to another one, and come back when something else is next.
    #[test]
    fn what_shaders_write_of_a_depth_texture_goes_there_and_comes_back() {
        const ROW: u64 = 256;
        const SLICE: u64 = 64 * ROW;
        let Some(gpu) = Gpu::get() else { return };
        let device = &gpu.device;
        let textures = Textures::new(device).expect("textures");
        let tex = texture(&textures, 1, 3, 53, DEPTH | UNORDERED);
        let twin = tex.twins[0].clone().expect("one for shaders to write");
        let bytes = crate::render::testgpu::committed(device, D3D12_HEAP_TYPE_DEFAULT, 6 * SLICE, D3D12_RESOURCE_FLAG_NONE);
        let texels: Vec<u8> = (0..3 * SLICE / 2).flat_map(|i| ((i * 37 + 11) as u16).to_le_bytes()).collect();
        gpu.write_buffer(&bytes, 0, &texels);
        let slice = |s| Range { mips: [0, 1], slices: [s, 1], planes: [0, 1] };
        let lent = |r: &ID3D12Resource| std::mem::ManuallyDrop::new(Some(r.clone()));
        let texel_side = |s: u32| D3D12_TEXTURE_COPY_LOCATION {
            pResource: lent(&tex.resource),
            Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
            Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: s },
        };
        let byte_side = |at: u64| D3D12_TEXTURE_COPY_LOCATION {
            pResource: lent(&bytes),
            Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
            Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
                PlacedFootprint: D3D12_PLACED_SUBRESOURCE_FOOTPRINT {
                    Offset: at,
                    Footprint: D3D12_SUBRESOURCE_FOOTPRINT { Format: windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT(53), Width: 64, Height: 64, Depth: 1, RowPitch: ROW as u32 },
                },
            },
        };
        // Views of what shaders write, one for each slice: where the processor finds them, and where the card does.
        // SAFETY: heaps of our own, views of a live texture.
        let (seen, plain, step) = unsafe {
            let heap = |flags| -> ID3D12DescriptorHeap {
                let desc = D3D12_DESCRIPTOR_HEAP_DESC { Type: D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV, NumDescriptors: 3, Flags: flags, NodeMask: 0 };
                device.CreateDescriptorHeap(&desc).expect("a heap")
            };
            let (seen, plain) = (heap(D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE), heap(D3D12_DESCRIPTOR_HEAP_FLAG_NONE));
            let step = device.GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV);
            for s in 0..3 {
                let asked = [57, 5, 0, s, 1, 0, 0, 0, 0, 0];
                let (w, _) = tex.view(Some(&asked), true).expect("a view for shaders to write");
                let w = crate::render::textures::as_desc::<D3D12_UNORDERED_ACCESS_VIEW_DESC, 10>(&w);
                for h in [&seen, &plain] {
                    let at = D3D12_CPU_DESCRIPTOR_HANDLE { ptr: h.GetCPUDescriptorHandleForHeapStart().ptr + (s * step) as usize };
                    device.CreateUnorderedAccessView(tex.viewed(true, 0), None, Some(&w), at);
                }
            }
            (seen, plain, step)
        };
        let write = |l: &ID3D12GraphicsCommandList7, s: u32, value: u32| {
            // SAFETY: the views just made; the heap stays until the work is done.
            unsafe {
                l.SetDescriptorHeaps(&[Some(seen.clone())]);
                let card = D3D12_GPU_DESCRIPTOR_HANDLE { ptr: seen.GetGPUDescriptorHandleForHeapStart().ptr + u64::from(s * step) };
                let here = D3D12_CPU_DESCRIPTOR_HANDLE { ptr: plain.GetCPUDescriptorHandleForHeapStart().ptr + (s * step) as usize };
                l.ClearUnorderedAccessViewUint(card, here, &twin, &[value; 4], &[]);
            }
        };
        let mut t = Tracker::default();
        t.enter();
        gpu.run(|l| {
            t.emit(l);
            // SAFETY: whole slices, both sides at home.
            let whole = windows::core::Interface::as_raw(&tex.resource) as usize;
            put(l, Wait::Nothing, &[barrier(whole, Layout::Home, Layout::Filled, None)]);
            (0..3).for_each(|s| unsafe { l.CopyTextureRegion(&texel_side(s), 0, 0, 0, &byte_side(u64::from(s) * SLICE), None) });
            put(l, Wait::Nothing, &[barrier(whole, Layout::Filled, Layout::Home, None)]);
            t.memory();
            // Slice 1: from home and home again.
            t.state(&tex, slice(1), true, true);
            t.emit(l);
            assert_eq!((t.counts.handed, t.layout(&tex, 1), t.layout(&tex, 0)), (1, Layout::Written, Layout::Home));
            write(l, 1, 0x1234);
            // Said twice before a command, there and back: nothing to do.
            t.state(&tex, slice(1), false, true);
            t.state(&tex, slice(1), true, true);
            t.memory();
            t.emit(l);
            assert_eq!(t.counts.handed, 1);
            t.state(&tex, slice(1), false, true);
            // Slice 2: a target, then written, then a target again, and home with the list's end.
            let target = [Bound { tex: tex.clone(), range: slice(2), layout: Layout::Depth }];
            t.bind(&target);
            t.emit(l);
            t.unbind();
            t.state(&tex, slice(2), true, true);
            t.emit(l);
            write(l, 2, 0x4321);
            t.state(&tex, slice(2), false, false);
            t.bind(&target);
            t.emit(l);
            assert_eq!((t.counts.handed, t.layout(&tex, 2)), (4, Layout::Depth));
            t.leave();
            t.emit(l);
        });
        let read_back = || {
            gpu.run(|l| {
                // SAFETY: as above.
                (0..3).for_each(|s| unsafe { l.CopyTextureRegion(&byte_side((3 + u64::from(s)) * SLICE), 0, 0, 0, &texel_side(s), None) });
            });
            let all = gpu.read_buffer(&bytes, 3 * SLICE, 3 * SLICE);
            // (Of each row what the texture has: 128 bytes.)
            move |s: u64, y: u64| all[(s * SLICE + y * ROW) as usize..][..128].to_vec()
        };
        let of = |value: u16| value.to_le_bytes().repeat(64);
        let row = read_back();
        for y in [0, 63] {
            assert_eq!(row(0, y), texels[(y * ROW) as usize..][..128], "nobody wrote the first slice");
            assert_eq!((row(1, y), row(2, y)), (of(0x1234), of(0x4321)));
        }
        // On a compute queue too.
        // SAFETY: objects of our own; the wait returns when the queue is done.
        unsafe {
            let queue: ID3D12CommandQueue =
                device.CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC { Type: D3D12_COMMAND_LIST_TYPE_COMPUTE, ..Default::default() }).expect("a queue");
            let allocator: ID3D12CommandAllocator = device.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_COMPUTE).expect("an allocator");
            let l: ID3D12GraphicsCommandList7 = device.CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_COMPUTE, &allocator, None).expect("a list");
            t.segment();
            t.enter();
            t.state(&tex, slice(0), true, true);
            t.emit(&l);
            write(&l, 0, 0x777);
            t.leave();
            t.emit(&l);
            l.Close().expect("closed");
            queue.ExecuteCommandLists(&[Some(windows::core::Interface::cast(&l).expect("a list"))]);
            let fence: ID3D12Fence = device.CreateFence(0, D3D12_FENCE_FLAG_NONE).expect("a fence");
            queue.Signal(&fence, 1).expect("a signal");
            fence.SetEventOnCompletion(1, Default::default()).expect("done");
        }
        let row = read_back();
        assert_eq!((row(0, 0), row(0, 63), row(1, 5), row(2, 5)), (of(0x777), of(0x777), of(0x1234), of(0x4321)));
        let said = gpu.complaints();
        assert!(said.is_empty(), "{}", said.join(" | "));
    }
    /// Depth with a stencil: compute programs write each half on its own, and the other one keeps what it has.
    #[test]
    fn both_halves_of_depth_with_a_stencil_go_there_and_come_back() {
        const ROW: u64 = 256;
        const PART: u64 = 64 * ROW;
        let Some(gpu) = Gpu::get() else { return };
        let device = &gpu.device;
        let textures = Textures::new(device).expect("textures");
        // Two slices; the parts in the buffer as the texture numbers them: depth, depth, stencil, stencil.
        let tex = texture(&textures, 1, 2, 118, DEPTH | UNORDERED);
        let bytes = crate::render::testgpu::committed(device, D3D12_HEAP_TYPE_DEFAULT, 8 * PART, D3D12_RESOURCE_FLAG_NONE);
        let mut first = vec![0u8; 4 * PART as usize];
        for i in 0..2 * PART as usize / 4 {
            first[4 * i..][..4].copy_from_slice(&((i % 9973) as f32 / 9973.0).to_le_bytes());
        }
        for (i, b) in first[2 * PART as usize..].iter_mut().enumerate() {
            *b = if i % 256 < 64 { (i * 7 / 3) as u8 } else { 0 };
        }
        gpu.write_buffer(&bytes, 0, &first);
        let lent = |r: &ID3D12Resource| std::mem::ManuallyDrop::new(Some(r.clone()));
        let texels = |part: u32| D3D12_TEXTURE_COPY_LOCATION {
            pResource: lent(&tex.resource),
            Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
            Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: part },
        };
        let place = |at: u64, part: u32| D3D12_TEXTURE_COPY_LOCATION {
            pResource: lent(&bytes),
            Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
            Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
                PlacedFootprint: D3D12_PLACED_SUBRESOURCE_FOOTPRINT {
                    Offset: at + u64::from(part) * PART,
                    Footprint: D3D12_SUBRESOURCE_FOOTPRINT {
                        Format: windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT(if part < 2 { 39 } else { 60 }),
                        Width: 64,
                        Height: 64,
                        Depth: 1,
                        RowPitch: ROW as u32,
                    },
                },
            },
        };
        // The views compute programs write through: 16-bit numbers and bytes, as the engine asks for them.
        // SAFETY: heaps of our own, views of a live texture.
        let (seen, plain, step) = unsafe {
            let heap = |flags| -> ID3D12DescriptorHeap {
                let desc = D3D12_DESCRIPTOR_HEAP_DESC { Type: D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV, NumDescriptors: 4, Flags: flags, NodeMask: 0 };
                device.CreateDescriptorHeap(&desc).expect("a heap")
            };
            let (seen, plain) = (heap(D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE), heap(D3D12_DESCRIPTOR_HEAP_FLAG_NONE));
            let step = device.GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV);
            for part in 0..4 {
                let (slice, plane) = (part % 2, part / 2);
                let (w, of) = tex.view(Some(&[[56, 62][plane as usize], 5, 0, slice, 1, plane, 0, 0, 0, 0]), true).expect("a view");
                assert_eq!(of.plane, plane);
                let w = crate::render::textures::as_desc::<D3D12_UNORDERED_ACCESS_VIEW_DESC, 10>(&w);
                for h in [&seen, &plain] {
                    let at = D3D12_CPU_DESCRIPTOR_HANDLE { ptr: h.GetCPUDescriptorHandleForHeapStart().ptr + (part * step) as usize };
                    device.CreateUnorderedAccessView(tex.viewed(true, plane), None, Some(&w), at);
                }
            }
            (seen, plain, step)
        };
        // A kind of light, as the engine writes it down and compares it, and bits beside it.
        let kind = |k: u32| k as f32 * 1.525_902_2e-5;
        let write = |l: &ID3D12GraphicsCommandList7, part: u32, value: u32| {
            // SAFETY: the views just made; the heap stays until the work is done.
            unsafe {
                l.SetDescriptorHeaps(&[Some(seen.clone())]);
                let card = D3D12_GPU_DESCRIPTOR_HANDLE { ptr: seen.GetGPUDescriptorHandleForHeapStart().ptr + u64::from(part * step) };
                let here = D3D12_CPU_DESCRIPTOR_HANDLE { ptr: plain.GetCPUDescriptorHandleForHeapStart().ptr + (part * step) as usize };
                if part < 2 {
                    l.ClearUnorderedAccessViewFloat(card, here, tex.viewed(true, 0), &[kind(value); 4], &[]);
                } else {
                    l.ClearUnorderedAccessViewUint(card, here, tex.viewed(true, 1), &[value; 4], &[]);
                }
            }
        };
        let read_back = || {
            gpu.run(|l| {
                // SAFETY: whole parts, both sides at home.
                (0..4).for_each(|p| unsafe { l.CopyTextureRegion(&place(4 * PART, p), 0, 0, 0, &texels(p), None) });
            });
            let all = gpu.read_buffer(&bytes, 4 * PART, 4 * PART);
            // (Of each row what the part has.)
            move |part: usize, y: usize| all[part * PART as usize + y * ROW as usize..][..if part < 2 { 256 } else { 64 }].to_vec()
        };
        let before = |part: usize, y: usize| first[part * PART as usize + y * ROW as usize..][..if part < 2 { 256 } else { 64 }].to_vec();
        let depth = |k: u32| kind(k).to_le_bytes().repeat(64);
        let mut t = Tracker::default();
        t.enter();
        gpu.run(|l| {
            t.emit(l);
            // SAFETY: whole parts, both sides at home.
            let whole = windows::core::Interface::as_raw(&tex.resource) as usize;
            put(l, Wait::Nothing, &[barrier(whole, Layout::Home, Layout::Filled, None)]);
            (0..4).for_each(|p| unsafe { l.CopyTextureRegion(&texels(p), 0, 0, 0, &place(0, p), None) });
            put(l, Wait::Nothing, &[barrier(whole, Layout::Filled, Layout::Home, None)]);
            t.memory();
            // The stencil of the second slice alone, then both halves of the first.
            t.state(&tex, Range { mips: [0, 1], slices: [1, 1], planes: [1, 1] }, true, true);
            t.emit(l);
            assert_eq!((t.counts.handed, t.layout(&tex, 3), t.layout(&tex, 1)), (1, Layout::Written, Layout::Home));
            write(l, 3, 0x85);
            t.state(&tex, Range { mips: [0, 1], slices: [0, 1], planes: [0, 2] }, true, true);
            t.emit(l);
            write(l, 0, 3);
            write(l, 2, 7);
            t.leave();
            t.emit(l);
        });
        let row = read_back();
        for y in [0, 31, 63] {
            assert_eq!((row(0, y), row(2, y)), (depth(3), vec![7; 64]), "row {y}: both halves written");
            assert_eq!((row(1, y), row(3, y)), (before(1, y), vec![0x85; 64]), "row {y}: the stencil alone");
        }
        // All of it at once, of which one part is written, on its way to be a target that is only compared.
        t.segment();
        t.enter();
        gpu.run(|l| {
            t.state(&tex, Range::whole(&tex), true, true);
            t.emit(l);
            write(l, 1, 254);
            t.state(&tex, Range::whole(&tex), false, false);
            t.bind(&[Bound { tex: tex.clone(), range: Range::whole(&tex), layout: Layout::DepthRead }]);
            t.emit(l);
            assert_eq!(t.layout(&tex, 1), Layout::DepthRead);
            t.leave();
            t.emit(l);
        });
        let row = read_back();
        for y in [0, 63] {
            assert_eq!((row(0, y), row(1, y), row(2, y), row(3, y)), (depth(3), depth(254), vec![7; 64], vec![0x85; 64]), "row {y}");
        }
        let said = gpu.complaints();
        assert!(said.is_empty(), "{}", said.join(" | "));
    }
}
