//! What a context of the engine draws and dispatches, recorded into lists of ours (`docs/PC_RENDER.md`, "The recorder").
//!
//! One recorder for each context of the engine, used by the thread that has the context. At a draw it reads the state passes stored in the
//! context ([`super::engine`]), compares it with what its list has, and sets what differs. The engine's bits say only which of its tables
//! changed; everything else is read again each time, so nothing can be forgotten because a bit was missed.
//!
//! **Lists.** A list of ours is one of the things a list of the engine's has its queue do (its *token*: the engine goes on taking, closing and
//! publishing those; [`super::submit`]). Before the engine puts a wait or a write into its list, ours is ended ([`Recorder::end`]): what is
//! drawn then comes behind it, in the next one.
//!
//! **Tables.** A program's word for a table says where the words of its entries lie ([`super::views`]). A ready table of the engine's is a
//! run of persistent records, whose words are always there. One the engine would put together for the draw becomes a run of words of ours:
//! the slot of each persistent view, the short address of constants and raw bytes in the engine's arena, and a slot of the ring for the few
//! other views made for one draw.
use std::cell::Cell as Flag;
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Acquire, Ordering::Relaxed, Ordering::Release};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::core::Interface;

use super::ends::Ends;
use super::engine::{self, Engine, Pipe, Roots, TableLayout, at, block};
use super::fast::Map;
use super::asleep;
use super::kept::Kept;
use super::clock;
use super::combed;
use super::crash;
use super::created;
use super::live::Live;
use super::layouts::{self, Bound, Layout, Range, Tracker};
use super::listing;
use super::order::{self, Mark, Part};
use super::sorted;
use super::parts::{self, Parts};
use super::pipelines::{Made, Rectangles};
use super::plan::{Plan, Run, Source, StagePlan, WordsAt};
use super::programs::{Program, Programs};
use super::rays::Rays;
use super::records::{Says, Words};
use super::resources::{self, Name, What};
use super::runs::{self, Runs};
use super::slow;
use super::space::{Space, Wants};
use super::targets::Targets;
use super::textures::{InPlace, Shape, Tex, Textures};
use super::views::{BLOCK, Blocks, DrawBuffer, Mapped, NULL, SYSTEM, TITLE, Views, WORDS, short_word};
use crate::d3d::err;
use crate::title::get;

/// A piece of the tables' buffer a recorder writes words and constants to.
const PIECE: u64 = 64 << 10;
/// Zeros that stand for constants and raw bytes nobody bound.
const NOTHING: u64 = 1 << 20;
/// No slot, no place, no value.
const NONE: u32 = u32::MAX;
/// Bytes that are written down of what a program that is looked at reads.
const LOOKED: u64 = 4096;
/// Views of a texture that show its copy ([`Recorder::sees_instead`]), since the start.
pub(super) static COPIES_READ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// See [`Recorder::sees_instead`].
struct Old {
    tex: Arc<Tex>,
    copy: ID3D12Resource,
    /// By the words of a view's record: the slot with the copy's; none: it is of something else.
    slots: Map<[u64; 4], Option<u32>>,
}

/// Entries of a table whose layout does not say how many it has.
const UNSAID: u32 = 64;

/// A list of ours that is being recorded.
pub(crate) struct Open {
    pub(crate) list: ID3D12GraphicsCommandList7,
    /// Whatever the lists' keeper wants to know it by.
    pub(crate) number: usize,
    /// Its number in a frame that is written down ([`listing`]).
    pub(crate) name: u64,
    /// The kinds of its work, while the card's time is taken ([`clock`]).
    pub(crate) marks: Vec<u64>,
    /// What its markers stand for, while the runtime keeps its commands ([`crash`]).
    pub(crate) crumbs: Vec<String>,
    /// It is for the queue beside the engine's, on which structures for rays are built while the graphics queue draws ([`Lists::beside`]).
    pub(crate) beside: bool,
    /// Nothing in it needs anything the engine's queue does: it need not wait for that.
    pub(crate) early: bool,
    /// Something in it wants what was built there: it waits for that.
    pub(crate) rays: bool,
    /// It is a frame's upscaling, for a queue of its own ([`Lists::upscales`]).
    pub(crate) upscales: bool,
    /// What it is of a frame, for the order it runs in ([`order`]).
    pub(crate) part: Part,
}

/// Whether something may be done to a texture before or behind a barrier of the engine's that none of our own changes of layout waits for. What is
/// copied into is at home as what is read is, and what shaders write stays in its layout from one dispatch to the next; targets and depth have barriers
/// of their own on both sides ([`Tracker::bind`]). (From Xiaohu 4.0.3, GPL-3.0-or-later.)
fn at_the_same_place(layouts: [u32; 2], access: [u32; 2]) -> bool {
    use super::waits::{COPY_DEST, NO_ACCESS, RESOLVE_DEST};
    // (`COMMON`, `UNORDERED_ACCESS`, `COPY_DEST`, `RESOLVE_DEST`, and the console's own for a picture that is shown.)
    matches!(layouts[0], 0 | 3 | 8 | 10 | 31) || matches!(layouts[1], 0 | 8 | 10 | 31) || access[1] & NO_ACCESS == 0 && access[1] & (COPY_DEST | RESOLVE_DEST) != 0
}

/// What the engine says of textures' states and of memory.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Said {
    /// It wants a texture in a state for the first time in its segment (5: shaders write it).
    First { object: usize, range: [u16; 3], state: u8 },
    /// A barrier: what waits for what (stages and accesses), the layouts before and after, the texture, the part.
    Texture { sync: [u32; 2], access: [u32; 2], layouts: [u32; 2], object: usize, sub: [u32; 6] },
    /// Buffers, or all memory: what was written must be seen.
    Memory { sync: [u32; 2], access: [u32; 2] },
    /// What nobody here can read.
    Everything,
}

/// What the engine says outside a draw or dispatch of ours, from inside functions of its own that a recorder calls or that call one: it is
/// written down here, and the recorder reads it before the next thing it records.
#[derive(Default)]
pub(crate) struct Inbox(Mutex<Vec<Said>>, AtomicBool);

impl Inbox {
    pub(crate) fn put(&self, said: impl IntoIterator<Item = Said>) {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).extend(said);
        self.1.store(true, Release);
    }
    fn take(&self) -> Vec<Said> {
        if self.1.swap(false, Acquire) { std::mem::take(&mut *self.0.lock().unwrap_or_else(|e| e.into_inner())) } else { Vec::new() }
    }
}

/// The barriers that wait in the engine's block at `b`; they are taken out of it.
///
/// # Safety
/// `b` is a block of a context of the engine's, on the thread that records into it.
pub(crate) unsafe fn waiting(b: usize) -> Vec<Said> {
    // SAFETY: the caller's; groups and records as the engine wrote them ([`block`]).
    unsafe {
        let groups = get::<u32>(b + block::GROUP_COUNT);
        let mut said = Vec::new();
        if groups == 0 {
            return said;
        }
        for g in 0..groups as usize {
            let group = b + block::GROUPS + 16 * g;
            let (kind, count, records) = (get::<u32>(group), get::<u32>(group + 4), get::<usize>(group + 8));
            // (`D3D12_GLOBAL_BARRIER`, `D3D12_TEXTURE_BARRIER`, `D3D12_BUFFER_BARRIER`: all begin with the stages and accesses.)
            let len = match kind {
                0 if records != 0 => 16,
                1 => 64,
                2 if records != 0 => 40,
                _ => {
                    said.push(Said::Everything);
                    continue;
                }
            };
            said.extend((0..count as usize).map(|i| {
                let record = records + len * i;
                let (sync, access) = (get(record), get(record + 8));
                if kind != 1 {
                    return Said::Memory { sync, access };
                }
                Said::Texture { sync, access, layouts: get(record + 16), object: get(record + 24), sub: get(record + 32) }
            }));
        }
        ((b + block::GROUP_COUNT) as *mut [u64; 2]).write([0; 2]);
        ((b + block::GROUP_ROOM) as *mut u64).write(0);
        said
    }
}

/// Who keeps our lists and runs them in the engine's order ([`super::submit`]).
pub(crate) trait Lists: Send + Sync {
    /// `compute`: for the context of a compute queue.
    fn open(&self, compute: bool) -> Result<Open, String>;
    /// Whether lists of a graphics context's that only build structures go to a queue of their own ([`Open::beside`]). `open(true)` makes one.
    fn beside(&self) -> bool {
        false
    }
    /// Whether a frame's upscaling may go to a queue of its own, beside the next frame's first draws.
    fn upscales(&self) -> bool {
        false
    }
    /// The list is closed and runs in front of the engine's list `token`.
    fn send(&self, open: Open, token: usize);
    /// Nothing in it is worth running.
    fn waste(&self, open: Open);
    /// Runs `f` when there is no list that was begun and that the card is not through with; none is begun meanwhile. An error: it did not come to
    /// that soon; so many were not sent yet, and so many the card had.
    fn still(&self, f: &mut dyn FnMut()) -> Result<(), [usize; 2]>;
    /// Whether the card is through with every list that was begun before `when`, and none of those is still being recorded.
    fn through(&self, when: Instant) -> bool;
}

/// Everything recorders share.
pub(crate) struct Renderer {
    pub(crate) device: ID3D12Device,
    pub(crate) engine: Engine,
    pub(crate) space: Arc<Space>,
    pub(crate) textures: Arc<Textures>,
    pub(crate) views: Arc<Views>,
    /// Pieces of the tables' buffer behind the persistent words.
    pieces: Blocks,
    pub(crate) programs: Programs,
    pub(crate) lists: Arc<dyn Lists>,
    pub(crate) ends: Ends,
    uploads: Uploads,
    queries: Queries,
    /// Indirect arguments: draws, indexed draws, dispatches, mesh draws.
    signatures: [ID3D12CommandSignature; 4],
    parts: Parts,
    /// Neighbouring mesh draws in one call.
    pub(crate) joined: Runs,
    /// Which programs of reflections had nothing to do for long.
    pub(super) past: asleep::Past,
    windows: runs::Windows,
    nothing: Mapped,
    pub(crate) kept: Kept,
    pub(crate) rays: Rays,
    pub(crate) counts: Counts,
    whys: Mutex<HashMap<String, u64>>,
}

/// Makes the numbers since the start ([`Counts`], for all recorders) and those a recorder has counted since it gave its own in ([`Tally`]). A line
/// of the processor's cache that several threads write costs each of them more than the work that is counted there.
macro_rules! counts {
    ($($(#[$doc:meta])* $name:ident,)*) => {
        /// Since the start.
        #[derive(Default)]
        pub(crate) struct Counts {
            $($(#[$doc])* pub(crate) $name: AtomicU64,)*
        }

        #[derive(Default)]
        pub(crate) struct Tally {
            $($name: u64,)*
        }

        impl Counts {
            fn take(&self, tally: &mut Tally) {
                let t = std::mem::take(tally);
                $(if t.$name != 0 {
                    self.$name.fetch_add(t.$name, Relaxed);
                })*
            }
        }
    };
}

counts! {
    /// Calls with barriers, the layouts they change, and of those what a list began with and what copies did.
    barriers,
    changes,
    entered,
    handed,
    draws,
    dispatches,
    indirect,
    /// Draws of far windows that waited for what says which there are.
    windows,
    clears,
    /// Those of a depth or stencil through a view that only tests it: nothing is cleared.
    kept,
    copies,
    lists,
    wasted,
    /// Left out: no target or no program (those the engine has not made a pipeline for yet: it leaves them out too), a quad mask that
    /// leaves nothing.
    left_out,
    not_made,
    masked,
    /// Tables put together for a draw, their words, and ready ones that needed words of their own.
    tables,
    table_words,
    /// Tables the engine bound something for that had it already, and entries that stayed and those that were others.
    tables_same,
    cells_kept,
    cells_new,
    /// Words of tables taken over from the way they were, and root arguments nothing was asked for again.
    words_kept,
    arguments_kept,
    /// Views for single draws that another draw of the list had made.
    views_again,
    ready_copied,
    /// Tables the engine has made itself, bound anew.
    ready,
    runs,
    runs_kept,
    /// Those that lie in a row already, and those another draw of the frame had copied.
    runs_in_place,
    runs_again,
    /// Entries of ready tables the engine has written.
    ready_written,
    /// Constants copied for a list, and their bytes.
    beside,
    beside_bytes,
    /// Lists that ended in front of their first rays ([`Recorder::first_rays`]).
    parted,
}

impl Renderer {
    #[expect(clippy::too_many_arguments, reason = "the parts it is made of")]
    pub(crate) fn new(
        device: &ID3D12Device,
        engine: Engine,
        space: Arc<Space>,
        textures: Arc<Textures>,
        views: Arc<Views>,
        programs: Programs,
        lists: Arc<dyn Lists>,
    ) -> Result<Renderer, String> {
        let signature = |kind, stride| {
            let argument = D3D12_INDIRECT_ARGUMENT_DESC { Type: kind, ..Default::default() };
            let desc = D3D12_COMMAND_SIGNATURE_DESC { ByteStride: stride, NumArgumentDescs: 1, pArgumentDescs: &argument, NodeMask: 0 };
            let mut s: Option<ID3D12CommandSignature> = None;
            // SAFETY: the description lives for the call.
            unsafe { device.CreateCommandSignature(&desc, None, &mut s) }.map_err(err("an indirect signature"))?;
            s.ok_or_else(|| "no indirect signature".to_owned())
        };
        let of = Arc::downgrade(&views);
        textures.on_birth(Box::new(move |object| {
            if let Some(views) = of.upgrade() {
                views.born(object);
            }
        }));
        let of = Arc::downgrade(&space);
        textures.on_leaving(Box::new(move |address, len| {
            if let Some(space) = of.upgrade() {
                space.no_longer(address, len);
            }
        }));
        let (of, all) = (Arc::downgrade(&views), lists.clone());
        textures.on_want_of_room(Box::new(move |these| {
            all.still(&mut || {
                if let Some(views) = of.upgrade() {
                    views.let_go_of(these);
                }
            })
        }));
        Ok(Renderer {
            signatures: [
                signature(D3D12_INDIRECT_ARGUMENT_TYPE_DRAW, 16)?,
                signature(D3D12_INDIRECT_ARGUMENT_TYPE_DRAW_INDEXED, 20)?,
                signature(D3D12_INDIRECT_ARGUMENT_TYPE_DISPATCH, 12)?,
                signature(D3D12_INDIRECT_ARGUMENT_TYPE_DISPATCH_MESH, 12)?,
            ],
            parts: Parts::new(device)?,
            joined: Runs::new(device)?,
            past: asleep::Past::new(device)?,
            windows: runs::Windows::default(),
            pieces: Blocks::new((views.tables.bytes - WORDS) / PIECE),
            nothing: Mapped::new(device, NOTHING)?,
            kept: Kept::new(space.clone()),
            rays: Rays::new(device, space.mapper())?,
            uploads: Uploads::new(device),
            queries: Queries::default(),
            device: device.clone(),
            engine,
            space,
            textures,
            views,
            programs,
            lists,
            ends: Ends::default(),
            counts: Counts::default(),
            whys: Mutex::default(),
        })
    }

    /// The texture of an object, if something was done with it so far or is now (`written`: shaders are to write it).
    fn texture(&self, object: usize, written: bool) -> Option<Arc<Tex>> {
        let there = self.textures.get(object);
        if there.is_some() || !written {
            return there;
        }
        match resources::what(object) {
            Some(What::Texture { desc, .. }) if Shape::of(&desc).drawn() => self.textures.of(object, &desc),
            _ => None,
        }
    }

    /// [`Self::texture`], for an object that may be none.
    pub(super) fn textures_of(&self, object: usize, written: bool) -> Option<Arc<Tex>> {
        if object == 0 { None } else { self.texture(object, written) }
    }

    /// The texture of the API object `object` is one the card writes: what is in it is in ours, and not in the title's memory.
    pub(crate) fn draws(&self, object: usize) -> bool {
        let drawn = || matches!(resources::what(object), Some(What::Texture { desc, .. }) if Shape::of(&desc).drawn());
        match self.textures.get(object) {
            Some(t) => !t.depth() && t.title.samples == 1,
            None => drawn(),
        }
    }

    /// Counts why something was not drawn, or not as the engine wants it.
    pub(crate) fn why(&self, why: &str) {
        let mut n = self.whys.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(c) = n.get_mut(why) {
            *c += 1;
        } else if n.len() < 200 {
            tracing::warn!(why, "PC renderer: something is not drawn as the engine wants it (counted from here on)");
            n.insert(why.to_owned(), 1);
        }
    }

    /// The same, and says the first few whole.
    pub(crate) fn why_of(&self, why: &str, what: impl FnOnce() -> String) {
        let first = self.whys.lock().unwrap_or_else(|e| e.into_inner()).get(why).is_none_or(|n| *n < 6);
        if first {
            tracing::info!(what = what(), why, "PC renderer: for example");
        }
        self.why(why);
    }

    /// The bytes at a title address as the card has them now, for people: 16 a line, as words and as numbers.
    fn bytes_at(&self, address: u64, len: u64) -> String {
        let len = len.min(LOOKED) & !3;
        let mut words = vec![0u32; (len / 4) as usize];
        // SAFETY: the room is that large. (Somebody may write the bytes meanwhile: they are for people to look at.)
        if !unsafe { self.space.read(address, words.as_mut_ptr().cast(), len) } {
            return "  no memory\n".into();
        }
        let mut text = String::new();
        for (i, row) in words.chunks(4).enumerate() {
            let hex: Vec<String> = row.iter().map(|w| format!("{w:08x}")).collect();
            let numbers: Vec<String> = row.iter().map(|&w| format!("{:.6e}", f32::from_bits(w))).collect();
            text.push_str(&format!("  {:4x}: {} | {}\n", 16 * i, hex.join(" "), numbers.join(" ")));
        }
        text
    }

    /// The texture of ours a view's record is for programs to write, and the view's words. (Quick to say no: most are buffers.)
    ///
    /// # Safety
    /// A record of the engine's, or 0.
    unsafe fn written_by(&self, record: u64) -> Option<(Arc<Tex>, Option<[u32; 10]>)> {
        if record == 0 {
            return None;
        }
        // SAFETY: the caller's.
        match unsafe { self.views.read(record) }? {
            Says::Unordered { resource, desc } if desc.is_none_or(|d| d[1] != super::decode::BUFFER) => Some((self.textures.get(resource.object)?, desc)),
            Says::Placed { unordered: true, resource, desc } if resource[0] != D3D12_RESOURCE_DIMENSION_BUFFER.0 as u32 => {
                let object = self.textures.target_at(u64::from(desc[10]) | u64::from(desc[11]) << 32)?;
                Some((self.textures.get(object)?, desc[..10].try_into().ok()))
            }
            _ => None,
        }
    }

    /// What a view's record says, for people.
    ///
    /// # Safety
    /// A record of the engine's, or 0.
    pub(crate) unsafe fn of_record(&self, record: u64) -> String {
        if record == 0 {
            return "-".into();
        }
        let of = |resource: Name| match resource.what() {
            Some(What::Buffer { address, bytes }) => format!("buffer {:#x}+{bytes:#x}", self.space.title_address(address)),
            Some(What::Texture { desc, .. }) => match self.textures.get(resource.object) {
                Some(t) => format!("tex{}", t.id),
                None => format!("file({}x{} format {})", desc[4], desc[6], desc[8]),
            },
            None => format!("nobody's {:#x}", resource.object),
        };
        // SAFETY: the caller's.
        unsafe {
            match self.views.read(record) {
                Some(Says::Constant { address, size }) => format!("{:#x}+{size:#x}", self.space.title_address(address)),
                Some(Says::Shader { resource, desc } | Says::Unordered { resource, desc }) => {
                    let words = desc.filter(|d| d[1] == 1 || self.textures.get(resource.object).is_none());
                    of(resource) + &words.map_or(String::new(), |d| format!("{d:x?}").replace(", ", ","))
                }
                Some(Says::Placed { resource, desc, .. }) => {
                    let address = u64::from(desc[10]) | u64::from(desc[11]) << 32;
                    let ours = || {
                        let object = self.textures.target_at(address).or_else(|| self.textures.copied_at(address))?;
                        self.textures.get(object).map(|t| format!("tex{}", t.id))
                    };
                    match ours().filter(|_| resource[0] != D3D12_RESOURCE_DIMENSION_BUFFER.0 as u32) {
                        Some(tex) => format!("{tex}@{address:#x}[{:x},{:x}]", desc[0], desc[1]),
                        None => format!("placed({}x{},f{},{address:#x})", resource[4], resource[6], desc[0]),
                    }
                }
                None => format!("nothing{:x?}", get::<[u32; 8]>(record as usize)).replace(", ", ","),
            }
        }
    }

    /// The engine ended a frame. What is given back by the number of frames goes on if it counts ([`super::ends`]).
    pub(crate) fn frame(&self) {
        super::card::look();
        if !self.ends.frame(Instant::now(), |when| self.lists.through(when)) {
            return;
        }
        self.pieces.frame();
        self.kept.frame();
        self.uploads.frame();
        self.space.frame();
        self.textures.frame();
        self.views.frame();
        self.rays.frame();
    }

    pub(crate) fn line(&self) -> String {
        let c = &self.counts;
        let n = |v: &AtomicU64| v.load(Relaxed);
        let mut whys: Vec<(String, u64)> = self.whys.lock().unwrap_or_else(|e| e.into_inner()).iter().map(|(k, v)| (k.clone(), *v)).collect();
        whys.sort_by_key(|(_, c)| std::cmp::Reverse(*c));
        whys.truncate(16);
        format!(
            "recorded: {} draws, {} dispatches ({} of both with arguments of the card's, {} of far windows after a wait), {} clears ({} of a depth that is only tested: kept), {} copies in {} lists ({} with nothing in them); left out {} ({} of them because the engine has no pipeline for them yet) and {} by \
             their quad mask; {} tables of {} words ({} more were the same as before; {} entries stayed, {} were others; {} words and {} root arguments kept, {} views of draws again), {} ready ones ({} copied); {} runs of views copied, {} kept, {} in place, {} copied before in the frame; {} entries of ready tables written; {} constants copied for a list ({} KiB); pieces: at most {} a frame, {} too \
             many; {whys:?}",
            n(&c.draws),
            n(&c.dispatches),
            n(&c.indirect),
            n(&c.windows),
            n(&c.clears),
            n(&c.kept),
            n(&c.copies),
            n(&c.lists),
            n(&c.wasted),
            n(&c.left_out),
            n(&c.not_made),
            n(&c.masked),
            n(&c.tables),
            n(&c.table_words),
            n(&c.tables_same),
            n(&c.cells_kept),
            n(&c.cells_new),
            n(&c.words_kept),
            n(&c.arguments_kept),
            n(&c.views_again),
            n(&c.ready),
            n(&c.ready_copied),
            n(&c.runs),
            n(&c.runs_kept),
            n(&c.runs_in_place),
            n(&c.runs_again),
            n(&c.ready_written),
            n(&c.beside),
            n(&c.beside_bytes) >> 10,
            n(&self.pieces.most),
            n(&self.pieces.over),
        ) + &format!(
            "; {} barriers with {} changes of layouts ({} at the beginning of a list, {} by a copy); {} lists ended in front of their first rays",
            n(&c.barriers),
            n(&c.changes),
            n(&c.entered),
            n(&c.handed),
            n(&c.parted)
        ) + "; " + &layouts::line()
    }
}

/// What a draw draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Work {
    Vertices { count: u32, instances: u32, first: u32 },
    Indices { count: u32, instances: u32, first: u32, base: i32 },
    Groups { count: u32 },
    /// Arguments the card reads at a title address: of [`Work::Vertices`], [`Work::Indices`] or [`Work::Groups`] (0, 1, 3).
    Indirect { kind: usize, address: u64 },
}

/// Where a table's entry leads.
#[derive(Clone, Copy, Debug)]
struct Cell {
    /// The engine's record (0: nobody bound anything and the layout does not say what stands for it).
    record: u64,
    /// Its slot in our heap, or [`NONE`]: a view made for one draw that none was made for yet.
    slot: u32,
    /// The word with its short address, 0 where it has none (persistent records: ask their slot).
    short: u32,
    /// The card's address of its bytes (0: no bytes).
    va: u64,
    /// Whether `slot`, `short` and `va` are found out.
    known: bool,
    /// The number ([`Recorder::stamps`]) of the change that brought it: what was made of the entry then is still right.
    since: u64,
}

const EMPTY: Cell = Cell { record: 0, slot: NULL, short: 0, va: 0, known: true, since: 0 };

/// Words written for a table: whether with raw views' shifts, for whose special entries (a plan's address; 0: nobody's), where, up to which change, and the
/// words. Of the next change only what is another entry is worked out again.
struct Written {
    packed: bool,
    whose: usize,
    at: u64,
    seen: u64,
    words: Vec<u32>,
}

/// What a root argument was made of: the change of the entry (or the address), and which entry of which table by what kind of argument.
#[derive(Clone, Copy, PartialEq, Eq)]
struct MadeOf {
    since: u64,
    what: u32,
}
const NOWHERE: MadeOf = MadeOf { since: 0, what: NONE };

/// One of the engine's tables as it is bound now.
#[derive(Default)]
struct Table {
    /// What it was made from: the layout and the ready table's address.
    layout: usize,
    ready: u64,
    dirty: bool,
    /// The slot of the first record of a ready table; [`NONE`]: the cells say what is in it.
    run: u32,
    cells: Vec<Cell>,
    /// For each cell that was looked up the record's words as they were then, if it is one made for a draw.
    said: Vec<[u64; 4]>,
    /// [`Views::turned`] when the cells were begun.
    turned: u64,
    /// A number no other content has (0: there is no table).
    stamp: u64,
    words: Vec<Written>,
}

impl Table {
    /// The change that brought an entry. (A ready table is known by its place.)
    #[inline]
    fn since(&self, entry: u32) -> u64 {
        if self.run != NONE { self.stamp } else { self.cells.get(entry as usize).map_or(0, |c| c.since) }
    }
}

/// What one kind of root arguments is set to in the list.
/// Which of a recorder's sets is for the row of a joined draw.
const ROW: usize = 2;
/// And which for one that is held back ([`sorted`]).
const HELD: usize = 3;

struct Set {
    signature: usize,
    system: bool,
    values: [u64; 64],
    /// What each of them was made of, with the shift of a raw view.
    from: [MadeOf; 64],
    shifts: [u8; 64],
    /// The same for runs of views: which run (0: none), the last change of what it shows in each table, and its shifts.
    runs: [(usize, [u64; 4], u32); 64],
    /// The root constants: at which parameter and how many ([`NONE`]: none yet), and the words. (A stage has one block of them, and there are two at most.)
    blocks: [(u32, u32); 2],
    words: [[u32; 64]; 2],
}

impl Default for Set {
    fn default() -> Self {
        Set { signature: 0, system: false, values: [u64::MAX; 64], from: [NOWHERE; 64], shifts: [0; 64], runs: [(0, [0; 4], 0); 64], blocks: [(NONE, 0); 2], words: [[0; 64]; 2] }
    }
}

impl Set {
    /// Another root signature is set: nothing of its arguments is.
    fn anew(&mut self, signature: usize) {
        (self.signature, self.system, self.blocks) = (signature, false, [(NONE, 0); 2]);
        self.values.fill(u64::MAX);
        self.from.fill(NOWHERE);
        self.runs.iter_mut().for_each(|r| r.0 = 0);
    }

    /// The argument was made of this, and nothing else was put there since.
    #[inline]
    fn stands(&self, param: u32, from: MadeOf) -> bool {
        self.from[param as usize] == from
    }

    /// The constants at a parameter are to be these. Whether they are already.
    fn has(&mut self, param: u32, words: &[u32]) -> bool {
        let Some(n) = self.blocks.iter().position(|b| b.0 == param).or_else(|| self.blocks.iter().position(|b| b.0 == NONE)) else { return false };
        let kept = &mut self.words[n][..words.len()];
        if self.blocks[n] == (param, words.len() as u32) && *kept == *words {
            return true;
        }
        self.blocks[n] = (param, words.len() as u32);
        kept.copy_from_slice(words);
        false
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Constants,
    Shader,
    Unordered,
    Views,
}

/// The fixed state the list has.
#[derive(Default, PartialEq, Clone, Copy)]
struct Fixed {
    viewport: Option<[u32; 6]>,
    scissor: Option<[i32; 4]>,
    blend: Option<[u32; 4]>,
    stencil: Option<u32>,
    bounds: Option<[u32; 2]>,
    topology: Option<i32>,
    index: Option<(u64, u32, bool)>,
}

/// See the module.
pub(crate) struct Recorder {
    r: Arc<Renderer>,
    ctx: usize,
    /// The engine's block of the context's queue.
    block: usize,
    compute_queue: bool,
    /// What is recorded now is for the queue beside the engine's ([`Open::beside`]).
    other: bool,
    /// What the open list is of a frame ([`order`]); whether what is recorded now is lighting for the queue beside; whether it may stand between shadow
    /// maps and lighting; whether it is of the pass for the shadows of what light goes through, and the targets of that (in the segment that finishes the
    /// surfaces).
    part: Part,
    light: bool,
    harmless: bool,
    translucent: bool,
    pass: Option<[usize; 2]>,
    /// Nothing is in the open list but shadow maps ([`Self::shadows_alone`]) and culling; and whether anything was drawn there.
    alone: bool,
    drew: bool,
    /// The engine's segment is the one that finishes the surfaces (its lists may be several); and what the last rays were written into.
    surfaces: bool,
    traced: u64,
    /// The engine's list `open` was begun for is closed, but its segment goes on: so does ours, which runs in front of the next one.
    loose: bool,
    open: Option<Open>,
    /// The engine's list that has ours run.
    token: usize,
    /// Our list's number and the calls written down of it ([`listing`]).
    number: u64,
    calls: u32,
    /// The draws of the power lines so far ([`created::lines_due`]).
    lines: u32,
    inbox: Arc<Inbox>,
    /// Something was recorded that is worth running.
    worked: bool,
    pub(crate) tracker: Tracker,
    tally: Tally,
    /// Graphics, compute.
    /// What is set for draws and for dispatches; and what would be, for the mesh program of a draw that joins others ([`Self::join`]).
    sets: [Set; 4],
    /// Which of them the arguments of a draw go to: the first, or the last, which nobody tells the list of.
    into: usize,
    /// The words of the last stage that went there.
    said: [u32; 64],
    /// The run and the stretch of joined draws; whether nothing came behind the run's last draw yet, and nothing but draws since the stretch began.
    at_run: runs::At,
    run_open: Flag<bool>,
    /// What ended the last run ([`runs::ENDS`]).
    ended: Flag<u8>,
    /// While the pixel program of a joined draw is seen to: which entries it reads by its tables' words. And the words each table had for it last: where, packed,
    /// whose, how many, and the last change they know.
    seen: Option<*const [(u8, u32)]>,
    told: [Option<(u64, bool, usize, usize, u64)>; 4],
    stretch_open: Flag<bool>,
    /// Joined draws the list is not told of yet.
    held: sorted::Held,
    /// The programs of a reflection that are recorded now.
    asleep: asleep::Stretch,
    /// The buffers whose raw views it knows ([`runs::Windows`]).
    windows: Vec<[u64; 3]>,
    /// What was made of a view for one draw, by the 32 bytes of its record: right as long as the list is recorded.
    known: Map<[u64; 4], Cell>,
    tables: [[Table; 4]; 2],
    stamps: u64,
    fixed: Fixed,
    vertices: Vec<D3D12_VERTEX_BUFFER_VIEW>,
    state: usize,
    targets: Targets,
    /// The targets bound in the list are the context's (views and depth's sampled byte).
    targets_of: Option<([usize; 9], u32)>,
    /// Those the list has: the heaps' round, their slots and how many are colours. (The engine says that they changed with nearly every change of a pipeline.)
    targets_set: Option<(u32, [usize; 9], u32)>,
    /// The value for the stencil of the draw at hand ([`Self::set_stencil`]).
    stencil: Option<u32>,
    bound: Vec<Bound>,
    /// The engine's pipeline record of the last draw, and the program of the API object in use.
    object: usize,
    program: Option<(usize, Arc<Program>)>,
    /// Runs of views put together in this list, with their raw views' shifts: by run and the tables' stamps.
    runs: Map<(usize, [u64; 4]), (u32, u32)>,
    /// The runs of views copied in a frame, by the slots they were copied from: most draws with other tables show the same ones.
    copies: Map<Box<[u32]>, u32>,
    /// How often textures went from under the views so far ([`Views::let_go_of`]): copies from before that may show one.
    went: u64,
    /// The frame in which the piece and the block of the ring were taken.
    frame: u64,
    /// Constants copied for this list, by the title's address and size: their places in the tables' buffer.
    beside: Map<(u64, u32), (u64, u64)>,
    /// A texture that another is read in place of ([`Self::sees_instead`]).
    old: Option<Old>,
    /// Queries that have begun in this list.
    asking: Vec<Asking>,
    /// Our piece of the tables' buffer and our block of the ring, and what is used of them.
    piece: (u64, u64),
    ring: (u64, u32),
    /// What builds of structures work in.
    bench: Option<structures::Bench>,
    kept: Option<structures::Kept>,
    /// Where the numbers of groups of a dispatch go that is cut into parts, and the first group of the part that is recorded.
    cuts: Option<parts::Room>,
    first_group: u32,
}

/// Reads a `T` of the context.
macro_rules! ctx {
    ($s:expr, $at:expr) => {
        peek($s.ctx + $at)
    };
    ($s:expr, $at:expr, $t:ty) => {
        peek::<$t>($s.ctx + $at)
    };
}

/// See [`ctx`].
#[inline(always)]
fn peek<T: Copy>(place: usize) -> T {
    // SAFETY: a place in the context, whose thread we are on (every caller's promise).
    unsafe { get(place) }
}

/// Far windows are drawn when the card has worked out which there are (`LARP_PC_WINDOW_WAIT=0`: as the engine asks for it, without).
fn waits_for_windows() -> bool {
    static WAITS: super::live::Live = super::live::Live::new("LARP_PC_WINDOW_WAIT");
    WAITS.get() != Some(0)
}

/// Whether what paints a film's bars is left out for a picture and a depth of these sizes. The engine draws it behind the upscaler, in texels of the
/// larger picture, but onto the depth the scene was drawn with: of 1080 rows below a picture of 2160 the 104 of the bar at the top are the bar and 44
/// more, which get the depth of a corner at twice its size. What reads the depth afterwards shows them as a strip below the bar, black or of an old
/// picture. The interface draws the bars once more, over everything. `LARP_PC_BARS_DEPTH=1`: as the engine wants it.
fn bars_miss([picture, depth]: [[u64; 2]; 2]) -> bool {
    static AS_IT_WAS: super::live::Live = super::live::Live::new("LARP_PC_BARS_DEPTH");
    (picture[0] > depth[0] || picture[1] > depth[1]) && AS_IT_WAS.get() != Some(1)
}

#[path = "transfer.rs"]
mod transfer;
use transfer::{Asking, Queries, Uploads};
#[path = "structures.rs"]
mod structures;

impl Recorder {
    /// `compute_queue`: the context records for a compute queue.
    pub(crate) fn new(r: Arc<Renderer>, ctx: usize, compute_queue: bool, inbox: Arc<Inbox>) -> Result<Recorder, String> {
        Ok(Recorder {
            targets: Targets::new(&r.device)?,
            r,
            ctx,
            block: ctx + if compute_queue { engine::COMPUTE_BLOCK } else { engine::GRAPHICS_BLOCK },
            compute_queue,
            other: false,
            part: Part::Other,
            light: false,
            harmless: false,
            translucent: false,
            pass: None,
            alone: false,
            drew: false,
            surfaces: false,
            traced: 0,
            loose: false,
            open: None,
            token: 0,
            number: 0,
            calls: 0,
            lines: 0,
            inbox,
            worked: false,
            tracker: Tracker::default(),
            tally: Tally::default(),
            sets: Default::default(),
            into: 0,
            said: [0; 64],
            at_run: runs::At::default(),
            run_open: Flag::new(false),
            ended: Flag::new(0),
            seen: None,
            told: [None; 4],
            stretch_open: Flag::new(false),
            held: sorted::Held::default(),
            asleep: asleep::Stretch::default(),
            windows: Vec::new(),
            known: Map::default(),
            tables: Default::default(),
            stamps: 0,
            fixed: Fixed::default(),
            vertices: Vec::new(),
            state: 0,
            targets_of: None,
            targets_set: None,
            stencil: None,
            bound: Vec::new(),
            object: 0,
            program: None,
            runs: Map::default(),
            copies: Map::default(),
            went: 0,
            frame: 0,
            beside: Map::default(),
            old: None,
            asking: Vec::new(),
            piece: (0, PIECE),
            ring: (0, BLOCK),
            bench: None,
            kept: None,
            cuts: None,
            first_group: 0,
        })
    }

    pub(crate) fn renderer(&self) -> Arc<Renderer> {
        self.r.clone()
    }

    /// The same for the time of a call, without another count of it: all threads that record would change that count, in one line of the
    /// processor's cache, dozens of times a draw.
    #[inline(always)]
    pub(super) fn shared<'a>(&self) -> &'a Renderer {
        // SAFETY: `self.r` is there until the recorder is gone and never becomes another; nobody keeps this longer than the call it is asked in.
        unsafe { &*Arc::as_ptr(&self.r) }
    }

    /// The work recorded from here on is of this kind ([`clock`], [`crash`]).
    #[inline]
    pub(super) fn mark(&mut self, kind: u64, name: impl Fn() -> String) {
        self.crumb(&name);
        self.let_go();
        if let Some(clock) = clock::running()
            && let Some(open) = &mut self.open
        {
            clock.mark(open, kind, name);
        }
    }

    /// Says of what comes next what it is, for when the card stops at it ([`crash`]).
    #[inline]
    pub(super) fn crumb(&mut self, name: impl Fn() -> String) {
        if crash::on()
            && let Some(open) = &mut self.open
        {
            crash::mark(open, name());
        }
    }

    /// Gives in what was counted here.
    pub(super) fn tell(&mut self) {
        let c = std::mem::take(&mut self.tracker.counts);
        self.tally.barriers += c.emitted;
        self.tally.changes += c.textures;
        self.tally.entered += c.entered;
        self.tally.handed += c.handed;
        self.r.counts.take(&mut self.tally);
    }

    #[inline(always)]
    fn put<T>(&self, at: usize, value: T) {
        // SAFETY: a place in the context, whose thread we are on (every caller's promise).
        unsafe { ((self.ctx + at) as *mut T).write(value) }
    }

    /// Where the arguments of an indirect draw or dispatch lie: `offset` bytes into a buffer of the engine's.
    ///
    /// # Safety
    /// `buffer` is a buffer object of the engine's, alive for the call.
    pub(crate) unsafe fn arguments_in(&self, buffer: usize, offset: u32) -> u64 {
        // SAFETY: the caller's.
        unsafe { (self.r.engine.address_of)(buffer) + transfer::within(buffer) + u64::from(offset) }
    }

    /// The list, as long as one is open.
    ///
    /// (Without a count of its references: to raise and lower that took 170 ns a draw, a seventh of all that a draw costs here. Lists live as long as the
    /// queues do, [`super::submit::Submission`], and nobody keeps this one.)
    #[inline]
    fn list(&mut self) -> std::mem::ManuallyDrop<ID3D12GraphicsCommandList7> {
        // (Whoever wants it puts something in it. A draw knows better: [`Self::draw`].)
        self.let_go();
        self.end_run(1);
        self.stretch_open.set(false);
        self.bare()
    }

    /// The list, for who sees to it themself what the draws before mean for theirs.
    #[inline]
    fn bare(&self) -> std::mem::ManuallyDrop<ID3D12GraphicsCommandList7> {
        let list = &self.open.as_ref().expect("a list is open").list;
        // SAFETY: an interface pointer as it is; it is never released, and the list is there for as long as it is open.
        std::mem::ManuallyDrop::new(unsafe { ID3D12GraphicsCommandList7::from_raw(list.as_raw()) })
    }

    /// Opens a list of ours: the next thing the engine's list has its queue do ([`super::submit::Order`]). `false`: there is none to be had.
    ///
    /// # Safety
    /// This and every other `unsafe` function here: the recorder's context is one of the engine's, and this is the thread that records
    /// into it.
    pub(crate) unsafe fn begin(&mut self) -> bool {
        let r = self.shared();
        let list = self.block + block::LIST;
        if self.open.as_ref().is_some_and(|o| o.beside != self.other || (self.part == Part::Light) != self.light || self.surfaces && (self.part == Part::Held) != self.translucent) {
            self.end();
        }
        let harmless = std::mem::take(&mut self.harmless);
        let take = if self.compute_queue { r.engine.take_async } else { r.engine.take };
        // SAFETY: the caller's; the engine's own functions for a block of a context of its.
        unsafe {
            let token = get::<usize>(list);
            if self.open.is_some() {
                if self.loose && token != 0 {
                    (self.loose, self.token) = (false, token);
                }
                if token == self.token || self.loose {
                    if self.part == Part::Between && !harmless {
                        self.part = Part::Other;
                    }
                    return true;
                }
                // (The engine closed its list without telling us: a way out we do not know.)
                r.why("a list of the engine's went before ours was ended");
                self.end();
            }
            if get::<usize>(list) == 0 {
                take(self.block);
            }
            self.token = get::<usize>(list);
        }
        if self.token == 0 {
            r.why("no list of the engine's to run ours in front of");
            return false;
        }
        match r.lists.open(self.compute_queue || self.other) {
            Ok(mut open) => {
                open.beside = self.other;
                self.number = listing::number();
                open.name = self.number;
                // SAFETY: a fresh list of ours; heaps that live as long as we do.
                unsafe { open.list.SetDescriptorHeaps(&r.views.heaps()) };
                self.open = Some(open);
            }
            Err(why) => {
                r.why(&why);
                return false;
            }
        }
        self.worked = false;
        self.calls = 0;
        self.sets = Default::default();
        self.end_run(0);
        self.stretch_open.set(false);
        self.told = [None; 4];
        self.known.clear();
        self.fixed = Fixed::default();
        self.vertices.clear();
        self.state = 0;
        self.targets_of = None;
        self.targets_set = None;
        self.runs.clear();
        self.beside.clear();
        // What is left of a piece or a block goes with its frame: some frames on it is another recorder's. (Each of the engine's: a copy shows what a
        // view was then.)
        let frame = r.ends.all();
        if self.frame != frame {
            (self.frame, self.piece.1, self.ring.1) = (frame, PIECE, BLOCK);
            self.copies.clear();
        }
        (self.alone, self.drew) = (!self.compute_queue && order::on(), false);
        self.part = match () {
            () if self.light => Part::Light,
            () if self.surfaces => if self.translucent { Part::Held } else { Part::Surfaces },
            () if harmless => Part::Between,
            () => Part::Other,
        };
        if std::mem::replace(&mut self.went, r.views.went()) != self.went {
            self.copies.clear();
        }
        // (What was looked up for another list may lie in room that is dealt out again.)
        self.tables.iter_mut().flatten().for_each(|t| {
            t.dirty = true;
            t.cells.clear();
        });
        self.tracker.enter();
        true
    }

    /// The engine does something with its own list that ours need not end for; `closes`: it begins another one in the same segment. (The lists of a
    /// segment run one after the other, with nothing of others between.)
    pub(super) fn goes_on(&mut self, closes: bool) {
        self.loose |= closes && self.open.is_some();
        // (Behind the end of a list everything is over and seen, and the engine leans on that.)
        if closes && self.open.is_some() && self.exact() {
            self.tracker.memory();
        }
    }

    /// Our list ends here, if one is open: it runs in front of the engine's list it was begun for.
    pub(crate) fn end(&mut self) {
        self.loose = false;
        self.let_go();
        self.asleep_over();
        let Some(mut open) = self.open.take() else { return };
        let r = self.shared();
        self.end_queries(&open.list);
        let read = self.tracker.leave();
        open.part = if self.part == Part::Other && self.alone && self.drew { Part::Shadows } else { self.part };
        r.views.settle();
        if self.worked {
            if let Some(clock) = clock::running() {
                clock.mark(&mut open, clock::HOME, || "back to the layouts between lists".into());
            }
            self.tracker.emit(&open.list);
            if self.compute_queue {
                // (The frame's end is on the other queue, which this one need not have come to by then.)
                read.iter().filter(|t| t.in_place.as_ref().is_some_and(InPlace::asked)).for_each(|t| self.put_in_place(&open.list, t));
            } else {
                r.textures.wrote(read);
            }
            if listing::on() {
                // SAFETY: the list's end; everything went home.
                unsafe { listing::left(self.number, &open.list, &r.device, self.tracker.seen()) };
            }
            if let Some(clock) = clock::running() {
                clock.close(&mut open);
            }
            // SAFETY: a list of ours, recorded on this thread.
            if let Err(e) = unsafe { open.list.Close() } {
                r.why(&format!("a list that does not close: {e}"));
                r.lists.waste(open);
                return;
            }
            self.tally.lists += 1;
            crash::sent(&mut open);
            r.lists.send(open, self.token);
        } else {
            self.tracker.forget();
            self.tally.wasted += 1;
            // SAFETY: as above.
            let _ = unsafe { open.list.Close() };
            r.lists.waste(open);
        }
        self.tell();
    }

    /// Records something of our own in a list by itself, with textures of ours lent to it ([`super::layouts::Layout::Lent`]). `false`: there is no list to be had.
    ///
    /// # Safety
    /// See [`Self::begin`].
    pub(crate) unsafe fn aside(&mut self, textures: &[Arc<Tex>], f: impl FnOnce(&ID3D12GraphicsCommandList7)) -> bool {
        self.end();
        // SAFETY: the caller's.
        if !unsafe { self.begin() } {
            return false;
        }
        textures.iter().for_each(|t| self.tracker.lend(t));
        self.mark(clock::ASIDE, || "lists of our own".into());
        let list = self.list();
        self.tracker.emit(&list);
        f(&list);
        textures.iter().for_each(|t| self.tracker.after_visit(t, Range::whole(t)));
        self.tracker.memory();
        self.worked = true;
        self.end();
        true
    }

    /// The same in two lists: `f` in one of the engine's queue, and `g` in one for a queue of its own behind it, with `textures` lent to it. What is recorded
    /// after that runs behind both. `false`: there is no such list to be had, and only `f` is recorded.
    ///
    /// # Safety
    /// See [`Self::begin`].
    pub(crate) unsafe fn aside_twice(&mut self, textures: &[ID3D12Resource], f: impl FnOnce(&ID3D12GraphicsCommandList7), g: impl FnOnce(&ID3D12GraphicsCommandList7)) -> bool {
        self.end();
        // SAFETY: the caller's.
        if !unsafe { self.begin() } {
            return false;
        }
        self.mark(clock::ASIDE, || "lists of our own".into());
        let list = self.list();
        self.tracker.emit(&list);
        f(&list);
        self.tracker.memory();
        self.worked = true;
        self.end();
        let r = self.shared();
        let mut open = match r.lists.open(true) {
            Ok(open) => open,
            Err(why) => {
                r.why(&why);
                return false;
            }
        };
        open.upscales = true;
        if let Some(clock) = clock::running() {
            clock.mark(&mut open, clock::ASIDE, || "lists of our own".into());
        }
        super::layouts::lent(&open.list, textures, false);
        g(&open.list);
        super::layouts::lent(&open.list, textures, true);
        if let Some(clock) = clock::running() {
            clock.close(&mut open);
        }
        // SAFETY: a list of ours, recorded on this thread.
        if let Err(e) = unsafe { open.list.Close() } {
            r.why(&format!("an upscaling's list that does not close: {e}"));
            r.lists.waste(open);
            return false;
        }
        self.tally.lists += 1;
        crash::sent(&mut open);
        r.lists.send(open, self.token);
        true
    }

    /// What is recorded in this segment from here on reads `copy` where the engine has it read `tex`: the next frame draws into that one meanwhile.
    pub(crate) fn sees_instead(&mut self, tex: Arc<Tex>, copy: ID3D12Resource) {
        self.old = Some(Old { tex, copy, slots: Map::default() });
    }

    /// The slot of an entry whose texture has such a copy.
    unsafe fn slot_of_old(&mut self, n: usize, i: usize, entry: u32) -> Option<u32> {
        // SAFETY: the caller's: a record of the engine's.
        unsafe {
            let record = self.cell(n, i, entry).record;
            let mut old = self.old.take()?;
            let slot = (record != 0).then(|| {
                let words = get::<[u64; 4]>(record as usize);
                if let Some(&known) = old.slots.get(&words) {
                    return known;
                }
                let r = self.shared();
                let slot = r.views.of_copy(|| self.ring_slots(1), record, &old.tex, &old.copy);
                if slot.is_some() {
                    COPIES_READ.fetch_add(1, Relaxed);
                }
                old.slots.insert(words, slot);
                slot
            });
            self.old = Some(old);
            slot.flatten()
        }
    }

    /// The engine's segment ended: what it said of textures is said anew.
    pub(crate) fn segment(&mut self) {
        (self.surfaces, self.translucent, self.pass) = (false, false, None);
        self.old = None;
        self.end();
        self.tracker.segment();
        // (Between two segments a recorder keeps no texture alive.)
        self.bound.clear();
        self.program = None;
        self.object = 0;
    }

    /// The bits raised for a draw or dispatch, after the passes that want to be called were; and those before that.
    ///
    /// The graphics context keeps two sets, one for its draws and one for its dispatches: what is raised counts for both, and each takes its
    /// own away. A compute queue's context has the raised bits alone.
    unsafe fn raised(&mut self, pipe: Pipe) -> (u64, u64) {
        const SETS: [(usize, u64); 2] = [(at::DRAW_BITS, engine::DRAW_MASK), (at::DISPATCH_BITS, engine::DISPATCH_MASK)];
        let pending: u64 = ctx!(self, at::PENDING);
        let own = usize::from(pipe == Pipe::Compute);
        let before = if pipe == Pipe::Async {
            pending
        } else {
            SETS.iter().for_each(|&(place, mask)| self.put(place, ctx!(self, place, u64) | pending & mask));
            self.put(at::PENDING, 0u64);
            ctx!(self, SETS[own].0)
        };
        let callback: usize = ctx!(self, at::CALLBACK);
        if before & engine::CALL_BACK != 0 && callback != 0 {
            let status: usize = ctx!(self, at::STATUS);
            // SAFETY: the context's status word, which the engine changes with locked instructions too; its callback, as it calls it.
            unsafe {
                let status = &*(status as *const std::sync::atomic::AtomicU32);
                status.fetch_add(0x400_0000, Relaxed);
                std::mem::transmute::<usize, extern "system" fn(usize, u64, usize)>(callback)(self.ctx, before, ctx!(self, at::CALLBACK_DATA));
                status.fetch_sub(0x400_0000, Relaxed);
            }
        }
        // With what the callback raised.
        let more: u64 = ctx!(self, at::PENDING);
        self.put(at::PENDING, 0u64);
        if pipe == Pipe::Async {
            return (before | more, before);
        }
        let ((mine, _), (others, mask)) = (SETS[own], SETS[1 - own]);
        let bits = ctx!(self, mine, u64) | more;
        self.put(mine, 0u64);
        self.put(others, ctx!(self, others, u64) | more & mask);
        (bits, before)
    }

    /// Notes which tables a pipe's bits say are others now.
    fn note_tables(&mut self, pipe: usize, bits: u64) {
        for (i, t) in self.tables[pipe].iter_mut().enumerate() {
            t.dirty |= bits & engine::table_bits(i) != 0;
        }
    }

    /// The engine's barriers that wait in the context: what they say of our textures.
    ///
    /// # Safety
    /// See [`Self::begin`].
    pub(crate) unsafe fn barriers(&mut self) -> bool {
        // (What was written down came before any barrier that waits now.)
        let mut said = self.inbox.take();
        // SAFETY: the caller's.
        said.extend(unsafe { waiting(self.block) });
        let any = !said.is_empty();
        for s in said {
            match s {
                Said::First { object, range, state } => self.first_use(object, range, state),
                Said::Texture { sync, access, layouts, object, sub } if self.exact() => {
                    let known = self.texture_state(layouts, object, sub);
                    if !known || at_the_same_place(layouts, access) {
                        self.waits_as_said(sync, access);
                    }
                }
                Said::Texture { layouts, object, sub, .. } => self.texture_barrier(layouts, object, sub),
                Said::Memory { sync, access } if self.exact() => self.waits_as_said(sync, access),
                Said::Memory { .. } => self.tracker.programs(),
                // (As it was, unless the wider wait is all there is.)
                Said::Everything => if self.exact() { self.tracker.memory() } else { self.tracker.programs() },
            }
        }
        any
    }

    /// Whether the engine's waits are given on as it says them ([`super::waits`]). (Not on a compute queue, which knows no word for what is drawn.)
    fn exact(&self) -> bool {
        static SET: Live = Live::new("LARP_PC_EXACT_WAITS");
        !self.compute_queue && !self.light && SET.get() == Some(1)
    }

    fn waits_as_said(&mut self, sync: [u32; 2], access: [u32; 2]) {
        if let Some(wait) = super::waits::Wait::said(sync, access) {
            self.tracker.as_said(wait);
        }
    }

    /// One texture barrier of the engine's: its layouts before and after, the texture, the part.
    pub(crate) fn texture_barrier(&mut self, layouts: [u32; 2], object: usize, sub: [u32; 6]) {
        const WRITTEN: u32 = 3;
        let [before, after] = layouts;
        // What a copy or shaders wrote, without a change of our layout to wait for it.
        match before {
            WRITTEN => self.tracker.programs(),
            8 | 10 => self.tracker.flushed(),
            _ => {}
        }
        _ = self.texture_state([before, after], object, sub);
    }

    /// The layout alone. Whether the texture is one of ours.
    fn texture_state(&mut self, layouts: [u32; 2], object: usize, sub: [u32; 6]) -> bool {
        const WRITTEN: u32 = 3;
        let after = layouts[1];
        let Some(tex) = self.r.texture(object, after == WRITTEN) else { return false };
        self.say_barrier("barrier", &tex, layouts);
        // (Targets become ones when they are bound.)
        let target = matches!(after, 2 | 4);
        self.tracker.state(&tex, Range::of_barrier(sub, &tex), after == WRITTEN, self.open.is_some() && !target);
        true
    }

    /// Tests: what the engine says of the pictures its ground is made of.
    fn say_barrier(&self, what: &str, tex: &Tex, layouts: [u32; 2]) {
        // (`LARP_PC_RENDER_SAID=330,1320`: those as wide as this.)
        static WIDE: std::sync::LazyLock<Vec<u64>> =
            std::sync::LazyLock::new(|| std::env::var("LARP_PC_RENDER_SAID").unwrap_or_default().split(',').filter_map(|w| w.trim().parse().ok()).collect());
        if listing::on() && WIDE.contains(&tex.title.width) {
            tracing::info!("SAID frame {} list {} call {}: {what} tex{} ({} format {}) {layouts:?}, open {}", self.r.space.frames(), self.number, self.calls, tex.id, tex.title.width, tex.title.format, self.open.is_some());
        }
    }

    /// The engine wants a texture in a state for the first time in its segment.
    pub(crate) fn first_use(&mut self, object: usize, range: [u16; 3], state: u8) {
        let written = state == super::layouts::WRITTEN_FIRST;
        if let Some(tex) = self.r.texture(object, written) {
            self.say_barrier("first use", &tex, [0, state.into()]);
            self.tracker.first(&tex, Range::of_engine(range, &tex), state, self.open.is_some());
        }
    }

    /// Records a draw with the state in the context.
    ///
    /// # Safety
    /// See [`Self::begin`].
    pub(crate) unsafe fn draw(&mut self, work: Work) {
        // SAFETY: the caller's, all the way down.
        unsafe {
            if let Some(pass) = self.pass {
                self.translucent = pass == [ctx!(self, at::TARGETS), ctx!(self, at::DEPTH)];
            }
            if !self.begin() {
                return;
            }
            let (bits, before) = self.raised(Pipe::Graphics);
            if before & engine::SHARED != 0 {
                self.put(at::DISPATCH_BITS, ctx!(self, at::DISPATCH_BITS, u64) | engine::SHARED);
            }
            self.note_tables(0, bits);
            if bits & engine::TARGETS != 0 {
                self.targets_of = None;
            }
            self.put(at::WORKED, 1u8);
            self.barriers();
            let r = self.shared();
            let list = self.bare();
            let Some(made) = self.graphics_program(bits) else {
                r.counts.left_out.fetch_add(1, Relaxed);
                self.write_down(Pipe::Graphics, "LEFT OUT (no pipeline)", None, None, None);
                return;
            };
            if let Err(why) = self.bind_targets(&list) {
                r.why(&why);
                r.counts.left_out.fetch_add(1, Relaxed);
                self.write_down(Pipe::Graphics, "LEFT OUT (targets)", None, None, None);
                return;
            }
            // (The colours are bound first and the depth last.)
            let size = |b: Option<&Bound>| b.map_or([0; 2], |b| [b.tex.title.width, b.tex.title.height.into()]);
            if self.program.as_ref().is_some_and(|(_, p)| p.paints_the_bars()) && bars_miss([size(self.bound.first()), size(self.bound.last())]) {
                self.write_down(Pipe::Graphics, "LEFT OUT (a film's bars)", None, None, None);
                return;
            }
            let (made, quad) = made;
            if self.alone {
                self.shadows_alone();
            }
            self.mark_draw();
            let Some(work) = self.fixed_state(&list, made, work) else {
                r.counts.left_out.fetch_add(1, Relaxed);
                self.write_down(Pipe::Graphics, "LEFT OUT (state)", None, None, None);
                return;
            };
            // (One with its number of groups in the call costs next to nothing by itself: it goes with others only where they are.)
            if (matches!(work, Work::Indirect { kind: 3, .. }) || matches!(work, Work::Groups { .. }) && self.run_open.get())
                && runs::on()
                && !listing::on()
                && !listing::watches()
                && self.join(&list, made, quad, work)
            {
                self.worked = true;
                self.tally.draws += 1;
                return;
            }
            self.let_go();
            self.end_run(2);
            self.set_stencil(&list, self.stencil);
            if !self.arguments(&list, Pipe::Graphics, made, quad) {
                r.counts.left_out.fetch_add(1, Relaxed);
                self.write_down(Pipe::Graphics, "LEFT OUT (arguments)", None, None, None);
                return;
            }
            if matches!(work, Work::Indirect { .. }) && waits_for_windows() && self.program.as_ref().is_some_and(|(_, p)| p.draws_far_windows()) {
                self.tracker.memory();
                r.counts.windows.fetch_add(1, Relaxed);
            }
            if self.tracker.emit_said(&list) {
                self.stretch_open.set(false);
            }
            if let Work::Groups { .. } | Work::Indirect { kind: 3, .. } = work
                && self.program.as_ref().is_some_and(|(_, p)| created::waits(p.mesh()))
            {
                static FIRST: [std::sync::Once; 2] = [const { std::sync::Once::new() }; 2];
                let lines = self.program.as_ref().is_some_and(|(_, p)| created::is_lines(p.mesh()));
                if !lines || created::lines_due(self.lines) {
                    layouts::after_the_draws(&list);
                }
                self.lines = self.lines.wrapping_add(u32::from(lines));
                let what = if lines { "the power lines" } else { "the plants in the fields" };
                FIRST[usize::from(lines)].call_once(|| tracing::info!("PC renderer: {what} are drawn, one draw behind the other (LARP_MESH_DRAIN)"));
            }
            let counted = if listing::on() { listing::count(&list) } else { None };
            let mut drawn = true;
            let began = slow::begins();
            match work {
                Work::Vertices { count, instances, first } => list.DrawInstanced(count, instances, first, 0),
                Work::Indices { count, instances, first, base } => list.DrawIndexedInstanced(count, instances, first, base, 0),
                Work::Groups { count } => list.DispatchMesh(count, 1, 1),
                Work::Indirect { kind, address } => drawn = self.indirect(&list, kind, address),
            }
            slow::is_over(began, || format!("to draw with {} ({work:?})", made.past()));
            if let Some(n) = counted {
                listing::counted(&list, n);
            }
            if !drawn {
                return;
            }
            if listing::on() {
                let (what, from) = match work {
                    Work::Vertices { count, instances, first } => (format!("draw {count} x {instances} from {first}"), None),
                    Work::Indices { count, instances, first, base } => (format!("indexed {count} x {instances} from {first} base {base}"), None),
                    Work::Groups { count } => (format!("mesh {count}"), None),
                    Work::Indirect { kind, address } => (format!("{} at {address:#x}", ["draw", "indexed", "", "mesh"][kind]), Some((kind, address))),
                };
                self.write_down(Pipe::Graphics, &what, from, Some((made, quad)), counted);
            }
            if listing::watches() {
                self.tell_of_writes(Pipe::Graphics, made, &format!("{work:?}"));
            }
            self.worked = true;
            self.tally.draws += 1;
        }
    }

    /// Cuts the numbers of groups the card reads at a title address into `parts` ([`super::parts`]): where the first of them is. `None`: they are nowhere. (The list
    /// has neither the pipeline nor the arguments of a dispatch any more.)
    ///
    /// # Safety
    /// See [`Self::begin`].
    unsafe fn cut(&mut self, list: &ID3D12GraphicsCommandList7, address: u64, [parts, whose]: [u32; 2]) -> Option<(ID3D12Resource, u64)> {
        let r = self.shared();
        let address = r.space.title_address(address);
        self.reach("arguments of the card's", address, parts::EACH);
        let from = r.space.va(address);
        if from == 0 {
            r.why("arguments of the card's outside the space");
            return None;
        }
        if self.cuts.is_none() {
            match parts::Room::new(&r.device) {
                Ok(room) => self.cuts = Some(room),
                Err(why) => {
                    r.why(&why);
                    return None;
                }
            }
        }
        let room = self.cuts.as_mut()?;
        let at = room.take(parts);
        let (buffer, to) = (room.buffer.clone(), room.va + at);
        self.tracker.memory();
        self.tracker.emit(list);
        // SAFETY: a list of ours; bytes that were seen to be there, and room for the parts.
        unsafe { r.parts.cut(list, from, to, parts, whose) };
        self.tracker.memory();
        self.state = 0;
        self.sets[1] = Set::default();
        Some((buffer, at))
    }

    /// The dispatch to come is the first of the open list that reads structures for rays, and there was work before it. The graphics queue waits for the builds
    /// in front of the list with it ([`Open::rays`]): what came before goes in a list of its own, and is done while they are still built. (12/27, trace n15:
    /// the queue stood still for 1.5 ms of each frame there, with 32 dispatches in front of the first ray.) Asked before the engine's barriers are taken:
    /// they belong to the new list.
    ///
    /// `LARP_PC_RAYS_SPLIT=0` (live): one list. (It was off for some hours of 12/27: the card did not come back in session q2. The builds read their instances while the
    /// engine wrote over them then ([`structures::Kept`]), with it and without; since that is mended 8 laps went well. Nothing it lets run beside the builds touches
    /// what they read: `victory-cache/scripts/rays_beside.py` on a written-down frame.)
    ///
    /// # Safety
    /// See [`Self::begin`].
    unsafe fn first_rays(&mut self) -> bool {
        static SPLIT: Live = Live::new("LARP_PC_RAYS_SPLIT");
        if self.compute_queue || !self.worked || self.open.as_ref().is_none_or(|o| o.rays || o.beside) || SPLIT.get() == Some(0) || !self.r.lists.beside() {
            return false;
        }
        // SAFETY: the caller's: the engine's program, as `dispatch` reads it.
        unsafe {
            let program: usize = ctx!(self, at::PROGRAM);
            if program == 0 || get::<u64>(program + 0x50) & 0x300_0000_0000_0000 == 0x200_0000_0000_0000 {
                return false;
            }
            let r = self.shared();
            let made = self.program_of(get::<usize>(program + 0x120)).and_then(|p| r.programs.ready(p, false));
            made.is_some_and(|m| m.plan.reads_rays())
        }
    }

    /// What is bound now is a shadow map and no more: a depth without a stencil, of sides that are powers of two. (The screen's has a stencil.) A lamp's has no
    /// culling of its own that tells it.
    pub(super) fn shadows_alone(&mut self) {
        let one = |b: &Bound| b.layout == Layout::Depth && b.tex.planes <= 1 && b.tex.title.width.is_power_of_two() && b.tex.title.height.is_power_of_two();
        self.alone &= matches!(&self.bound[..], [b] if one(b));
        self.drew = true;
    }

    /// What the program of the dispatch to come says of its list ([`order`]), and its hash.
    ///
    /// # Safety
    /// See [`Self::begin`].
    unsafe fn marked(&mut self) -> (Mark, u64) {
        // SAFETY: the caller's: the engine's program, as `dispatch` reads it.
        let object = unsafe {
            let program: usize = ctx!(self, at::PROGRAM);
            if program == 0 || get::<u64>(program + 0x50) & 0x300_0000_0000_0000 == 0x200_0000_0000_0000 { 0 } else { get::<usize>(program + 0x120) }
        };
        let program = if object == 0 { None } else { self.program_of(object).and_then(|p| p.compute()) };
        program.map_or((Mark::Nothing, 0), |p| (Mark::of(p), p))
    }

    /// What the rays of the dispatch to come are written into, in a number (the view at entry 14 of table 1). 0: nobody knows.
    ///
    /// # Safety
    /// See [`Self::begin`].
    unsafe fn traces_into(&self) -> u64 {
        // SAFETY: the caller's: a layout of the engine's, and a record it wrote.
        unsafe {
            let Some(roots) = Pipe::Compute.roots(self.ctx) else { return 0 };
            let Some(layout) = roots.table_at(1).and_then(|i| roots.layout(i)) else { return 0 };
            let (counts, mut lines) = layout.lines();
            for (kind, count) in counts.into_iter().enumerate() {
                for line in lines.by_ref().take(count) {
                    // (Those shaders write: asking for the others may bring bytes to the card.)
                    if kind == 1 && line.entry == 14 {
                        let record = self.r.engine.record(self.ctx, Pipe::Compute, kind, line);
                        return if record == 0 { 0 } else { get::<[u64; 4]>(record as usize).iter().fold(0xcbf2_9ce4_8422_2325, |h, w| (h ^ w).wrapping_mul(0x100_0000_01b3)) };
                    }
                }
            }
        }
        0
    }

    /// Records a dispatch with the state in the context; `indirect`: the card reads the numbers of groups at a title address.
    ///
    /// # Safety
    /// See [`Self::begin`].
    pub(crate) unsafe fn dispatch(&mut self, groups: [u32; 3], indirect: Option<u64>) {
        // SAFETY: the caller's, all the way down.
        unsafe {
            if self.compute_queue || !order::on() {
                self.alone = false;
                self.dispatched(groups, indirect);
                self.alone = false;
                return;
            }
            let (mark, program) = self.marked();
            if mark == Mark::Traces {
                self.traced = self.traces_into();
            } else if mark == Mark::Gathers {
                order::TRACED.store(self.traced, Relaxed);
            }
            let light = match mark {
                Mark::Light => true,
                Mark::Traces => self.traced != 0 && self.traced == order::TRACED.load(Relaxed),
                _ => self.open.is_some() && self.part == Part::Light && order::goes_on(program),
            };
            // (The pass for what light goes through culls between its clear and its draws.)
            self.translucent &= mark == Mark::Culls;
            (self.light, self.other, self.harmless) = (light, light, matches!(mark, Mark::Decals | Mark::Surfaces));
            self.dispatched(groups, indirect);
            (self.light, self.other) = (false, false);
            self.alone &= matches!(mark, Mark::Culls | Mark::Shadows);
            if self.open.is_none() {
                return;
            }
            match mark {
                Mark::Shadows if matches!(self.part, Part::Other | Part::Between) => self.part = Part::Shadows,
                Mark::Puddles if self.part == Part::Other => self.part = Part::Held,
                Mark::Surfaces if self.part == Part::Between => (self.part, self.surfaces) = (Part::Surfaces, true),
                _ => {}
            }
        }
    }

    /// Notes what a program that writes the surface of hair works with ([`combed`]).
    ///
    /// # Safety
    /// See [`Self::begin`].
    unsafe fn note_hair(&mut self, pipe: Pipe) {
        // SAFETY: the caller's: the records are the engine's, bound now.
        unsafe {
            let Some(i) = pipe.roots(self.ctx).and_then(|roots| roots.table_at(combed::TABLE)) else { return };
            let textures = combed::ENTRIES.map(|entry| {
                let record = self.cell(1, i, entry).record;
                if record == 0 {
                    return None;
                }
                let (Says::Shader { resource, .. } | Says::Unordered { resource, .. }) = self.r.views.read(record)? else { return None };
                self.r.textures.get(resource.object)
            });
            if let [Some(strands), Some(normals), Some(directions)] = textures {
                combed::note([strands, normals, directions]);
            }
        }
    }

    /// See [`Self::dispatch`].
    ///
    /// # Safety
    /// See [`Self::begin`].
    unsafe fn dispatched(&mut self, groups: [u32; 3], indirect: Option<u64>) {
        // SAFETY: the caller's, all the way down.
        unsafe {
            if self.first_rays() {
                self.tally.parted += 1;
                self.end();
            }
            if !self.begin() {
                return;
            }
            let pipe = if self.compute_queue { Pipe::Async } else { Pipe::Compute };
            let (bits, before) = self.raised(pipe);
            if pipe == Pipe::Compute && before & engine::SHARED != 0 {
                self.put(at::DRAW_BITS, ctx!(self, at::DRAW_BITS, u64) | engine::SHARED);
            }
            self.note_tables(1, bits);
            self.put(at::WORKED, 1u8);
            let waits = self.barriers();
            // What was drawn into is over, and may be read by this: the engine does not always say so. It paints the pages of its ground into three
            // pictures and packs them with a program right behind, with no barrier of its own for them. A console's card reads what is there; an RX
            // 6800 found pictures half written, and coloured blocks stood on the floor of the sea (12/27/2026). `LARP_PC_TARGETS_BACK=0`: as it was.
            static BACK: super::live::Live = super::live::Live::new("LARP_PC_TARGETS_BACK");
            if BACK.get() != Some(0) {
                self.tracker.unbind();
            }
            let r = self.shared();
            let program: usize = ctx!(self, at::PROGRAM);
            // (A program whose pipeline the engine has not made yet has another number there.)
            let object = if program == 0 || get::<u64>(program + 0x50) & 0x300_0000_0000_0000 == 0x200_0000_0000_0000 { 0 } else { get::<usize>(program + 0x120) };
            let made = self.program_of(object).and_then(|p| r.programs.ready(p, false));
            let Some(made) = made else {
                r.counts.left_out.fetch_add(1, Relaxed);
                self.write_down(pipe, "LEFT OUT (no pipeline)", None, None, None);
                return;
            };
            if !skipped().is_empty() && self.program.as_ref().is_some_and(|(_, p)| skips(skipped(), &p.names())) {
                r.why("a dispatch LARP_PC_RENDER_SKIP names");
                return;
            }
            if pipe == Pipe::Compute && asleep::on() && self.sleeps(indirect, waits) {
                return;
            }
            let list = self.list();
            if clock::running().is_some() || crash::on() {
                let names = self.program.as_ref().map(|(_, p)| p.names()).unwrap_or_default();
                self.mark(object as u64, || names.clone());
            }
            if !self.arguments(&list, pipe, made, 0) {
                r.counts.left_out.fetch_add(1, Relaxed);
                self.write_down(pipe, "LEFT OUT (arguments)", None, None, None);
                return;
            }
            // (What is bound is known from here on.)
            if let Some(program) = self.program.as_ref().and_then(|(_, p)| p.compute())
                && combed::wants(program)
            {
                self.note_hair(pipe);
            }
            // More groups than a PC promises go in parts, if the program can tell them apart.
            let (most, whose) = self.program.as_ref().map_or((1, 0), |(_, p)| (p.parts, p.whose));
            if most > 1 && indirect.is_some() && !made.plan.in_parts() {
                r.why_of("a large dispatch whose program knows of no parts", || made.past().to_string());
            }
            let mut parts = match indirect {
                _ if !made.plan.in_parts() => 1,
                None => groups[0].div_ceil(parts::MOST).max(1),
                Some(_) => most,
            };
            let cut = indirect.filter(|_| parts > 1).and_then(|address| self.cut(&list, address, [parts, whose]));
            if indirect.is_some() && cut.is_none() {
                parts = 1;
            }
            self.lay_out_what_it_writes(usize::from(pipe != Pipe::Graphics), made);
            if self.exact() && self.program.as_ref().is_some_and(|(_, p)| p.weighs_the_picture()) {
                self.tracker.memory();
            }
            self.tracker.emit_said(&list);
            let began = slow::begins();
            for part in 0..parts {
                if part != 0 || cut.is_some() {
                    self.first_group = part * parts::MOST;
                    self.arguments(&list, pipe, made, 0);
                }
                match (indirect, &cut) {
                    (None, _) if parts > 1 => list.Dispatch((groups[0] - part * parts::MOST).min(parts::MOST), groups[1], groups[2]),
                    (None, _) => list.Dispatch(groups[0], groups[1], groups[2]),
                    (Some(_), Some((buffer, at))) => {
                        list.ExecuteIndirect(&r.signatures[2], 1, buffer, at + parts::EACH * u64::from(part), None, 0);
                        self.tally.indirect += 1;
                    }
                    (Some(address), None) => {
                        if !self.indirect(&list, 2, address) {
                            return;
                        }
                    }
                }
            }
            self.first_group = 0;
            slow::is_over(began, || format!("to dispatch {} ({pipe:?}, {indirect:x?})", made.past()));
            if listing::on() {
                let mut what = indirect.map_or_else(|| format!("dispatch {} {} {}", groups[0], groups[1], groups[2]), |a| format!("dispatch at {a:#x}"));
                if parts > 1 {
                    what += &format!(" in {parts} parts");
                }
                self.write_down(pipe, &what, indirect.map(|a| (2, a)), Some((made, 0)), None);
            }
            if listing::watches() {
                self.tell_of_writes(pipe, made, &format!("{groups:?} {indirect:x?}"));
            }
            self.worked = true;
            self.tally.dispatches += 1;
        }
    }

    /// Whether the dispatch at hand is left out, for its program has had nothing to do for long ([`asleep`]).
    /// `waits`: the engine had something waited for just in front of it.
    fn sleeps(&mut self, indirect: Option<u64>, waits: bool) -> bool {
        let program = self.program.as_ref().and_then(|(_, p)| p.compute()).unwrap_or(0);
        let r = self.shared();
        if self.asleep.is_open() {
            let place = indirect.filter(|_| !waits || !self.asleep.began()).and_then(|a| r.space.place(r.space.title_address(a))).map(|(buffer, at)| (buffer.as_raw() as usize, at));
            if let Some(left_out) = self.asleep.takes(program, place) {
                return left_out;
            }
            self.asleep_over();
        }
        self.asleep.passes(program, &r.past, r.ends.all());
        false
    }

    /// The programs of a reflection are all recorded: their numbers are written down.
    fn asleep_over(&mut self) {
        if !self.asleep.is_open() {
            return;
        }
        if self.open.is_none() {
            self.asleep = Default::default();
            return;
        }
        let list = self.list();
        // (If all of them were left out, nobody has waited for the numbers yet.)
        self.tracker.emit(&list);
        let r = self.shared();
        // SAFETY: the list is open; the buffer is one of the space's, which stay.
        unsafe { r.past.keep(&list, &mut self.asleep, r.ends.all()) };
    }

    /// The textures a dispatch has bound for writing are laid out for that, whatever the engine said of them here. It says so once, and not always in the
    /// list that writes: the pictures of the light that rays bring are made ready at the end of one context's list, with nothing behind it, and
    /// written in another's. At the end of ours everything goes home; they were written while laid out for reading (12/28/2026, by all 33 programs of
    /// that light). `LARP_PC_WRITES_LAID=0`: as it was.
    ///
    /// # Safety
    /// See [`Self::begin`]; `made`'s arguments were just set.
    unsafe fn lay_out_what_it_writes(&mut self, n: usize, made: &Made) {
        static SET: super::live::Live = super::live::Live::new("LARP_PC_WRITES_LAID");
        let plan = &made.plan;
        let written = plan.stages.iter().flat_map(|s| s.uavs.iter().flat_map(|run| run.views.iter().map(|(_, v)| (v.slot, v.entry))));
        // (Those a program names by their number alone may be read or written: the view says which.)
        let all = written.chain(plan.slot_entries.iter().copied());
        if SET.get() == Some(0) {
            return;
        }
        // SAFETY: the caller's.
        let Some(roots) = (unsafe { if n == 0 { Pipe::Graphics } else if self.compute_queue { Pipe::Async } else { Pipe::Compute }.roots(self.ctx) }) else { return };
        for (slot, entry) in all {
            let Some(i) = roots.table_at(slot) else { continue };
            // SAFETY: the caller's: the record is the engine's, bound now.
            let Some((tex, words)) = (unsafe {
                let c = self.cell(n, i, entry);
                self.r.written_by(c.record)
            }) else {
                continue;
            };
            if !self.tracker.all_written(&tex)
                && let Some((_, part)) = tex.view(words.as_ref(), true)
            {
                self.tracker.write(&tex, Range::of_part(&part, part.plane));
            }
        }
    }

    /// The work of a draw begins: into these targets, and by these programs if that is asked for.
    fn mark_draw(&mut self) {
        if crash::on() {
            let names = self.program.as_ref().map(|(_, p)| p.names()).unwrap_or_default();
            self.crumb(|| format!("draw {names}"));
        }
        if let Some(clock) = clock::running()
            && let Some(open) = &mut self.open
        {
            let mut kind = DefaultHasher::new();
            let by_program = clock::wanted() > 1;
            (self.targets_of, by_program.then_some(self.object)).hash(&mut kind);
            let (bound, program) = (&self.bound, &self.program);
            clock.mark(open, kind.finish() | 1 << 63, || {
                let to: Vec<String> = bound.iter().map(|b| b.says()).collect();
                let names = program.as_ref().filter(|_| by_program).map(|(_, p)| p.names()).unwrap_or_default();
                format!("draws {names} to [{}]", to.join(" "))
            });
        }
    }

    unsafe fn indirect(&mut self, list: &ID3D12GraphicsCommandList7, kind: usize, address: u64) -> bool {
        let r = self.shared();
        let address = r.space.title_address(address);
        self.reach("arguments of the card's", address, 20);
        let Some((buffer, at)) = r.space.place(address) else {
            r.why("arguments of the card's outside the space");
            return false;
        };
        // SAFETY: a live buffer, a signature of ours; the caller's list.
        unsafe { list.ExecuteIndirect(&r.signatures[kind], 1, buffer, at, None, 0) };
        self.tally.indirect += 1;
        true
    }

    /// Sees to it that memory stands behind bytes named by an address alone.
    fn reach(&self, who: &'static str, address: u64, len: u64) {
        if address != 0 && !self.r.space.backed(address, len) {
            if let Err(why) = self.r.space.show(address, len, Wants::Always(who)) {
                self.r.why_of(&format!("an address without memory: {}", why.split(" at ").next().unwrap_or(&why)), || why.clone());
            }
        }
    }

    /// The program of an API object.
    /// Writes a call down, if the frame is ([`listing`]): just behind the call.
    ///
    /// # Safety
    /// As [`Self::draw`].
    unsafe fn write_down(&mut self, pipe: Pipe, call: &str, from: Option<(usize, u64)>, made: Option<(&Made, u32)>, counted: Option<u32>) {
        if !listing::on() {
            return;
        }
        let r = self.shared();
        let list = self.list();
        let mut what = format!(
            "{} {:x} {} {call}",
            match pipe {
                Pipe::Graphics => "G",
                Pipe::Compute => "C",
                Pipe::Async => "A",
            },
            self.ctx,
            self.program.as_ref().map_or_else(|| "?".to_owned(), |(_, p)| p.names()),
        );
        what.push_str(&std::mem::take(&mut self.tracker.last));
        if pipe == Pipe::Graphics {
            let to: Vec<String> = self.bound.iter().map(|b| b.says()).collect();
            what.push_str(&format!(" TO [{}]", to.join(" ")));
        }
        // SAFETY: the caller's.
        unsafe {
            if let (Some((made, quad)), Some(roots)) = (made, pipe.roots(self.ctx)) {
                if pipe == Pipe::Graphics && quad != 0xf {
                    what.push_str(&format!(" QUAD {quad:x}"));
                }
                let n = usize::from(pipe != Pipe::Graphics);
                let (_, _, shader, unordered) = pipe.values();
                let plan = made.plan.clone();
                let looked = self.program.as_ref().is_some_and(|(_, p)| listing::wanted(&p.names()));
                let mut bytes = String::new();
                if looked {
                    for stage in &plan.stages {
                        let views = [("t", &stage.srvs), ("u", &stage.uavs)];
                        let views = views.iter().flat_map(|(l, runs)| runs.iter().flat_map(|run| &run.views).map(move |(_, v)| (*l, v.slot, v.entry)));
                        let plain = stage.cbvs.iter().map(|v| ("b", v.slot, v.entry)).chain(stage.raw_srvs.iter().map(|v| ("r", v.slot, v.entry)));
                        for (letter, slot, entry) in plain.chain(views) {
                            let Some(i) = roots.table_at(slot) else { continue };
                            let record = self.cell(n, i, entry).record;
                            if let Some((address, len)) = r.views.bytes_shown(record) {
                                bytes.push_str(&format!("{letter}{slot}.{entry} at {address:#x}, {len:#x} bytes\n"));
                                bytes.push_str(&r.bytes_at(address, len));
                                if letter == "b" {
                                    bytes.push_str(&r.views.named_in(address, len, |slot| r.of_record(get::<u64>(r.engine.views) + 32 * u64::from(slot))));
                                }
                            }
                        }
                        for (letter, all, (first, count), values) in [("T", &stage.root_srvs, roots.shader, shader), ("U", &stage.root_uavs, roots.unordered, unordered)] {
                            for v in all {
                                let i = v.slot.wrapping_sub(first);
                                let address = if i < count { r.space.title_address(ctx!(self, values + 8 * usize::from(i))) } else { 0 };
                                bytes.push_str(&format!("{letter}{} at {address:#x}\n", v.slot));
                                bytes.push_str(&r.bytes_at(address, LOOKED));
                            }
                        }
                    }
                }
                for stage in &plan.stages {
                    for v in &stage.cbvs {
                        what.push_str(&format!(" b{}.{}={}", v.slot, v.entry, self.of_entry(n, &roots, v.slot, v.entry)));
                    }
                    for v in &stage.raw_srvs {
                        what.push_str(&format!(" r{}.{}={}", v.slot, v.entry, self.of_entry(n, &roots, v.slot, v.entry)));
                    }
                    for (letter, runs) in [("t", &stage.srvs), ("u", &stage.uavs)] {
                        for (_, v) in runs.iter().flat_map(|run| &run.views) {
                            what.push_str(&format!(" {letter}{}.{}={}", v.slot, v.entry, self.of_entry(n, &roots, v.slot, v.entry)));
                        }
                    }
                    for (letter, all, (first, count), values) in [("T", &stage.root_srvs, roots.shader, shader), ("U", &stage.root_uavs, roots.unordered, unordered)] {
                        for v in all {
                            let i = v.slot.wrapping_sub(first);
                            let address = if i < count { r.space.title_address(ctx!(self, values + 8 * usize::from(i))) } else { 0 };
                            what.push_str(&format!(" {letter}{}={address:#x}", v.slot));
                        }
                    }
                    for s in &stage.structures {
                        let at = roots.table_at(s.slot).and_then(|i| self.structure_named(n, i, s.entry)).unwrap_or(0);
                        what.push_str(&format!(" S{}.{}={at:#x}", s.slot, s.entry));
                    }
                }
                // (What a program takes by its number alone, which hand-written ones do: whether it reads or writes there only it knows.)
                for &(slot, entry) in &plan.slot_entries {
                    what.push_str(&format!(" n{slot}.{entry}={}", self.of_entry(n, &roots, slot, entry)));
                }
                if looked {
                    let from: Vec<String> = super::hooks::base().map(engine::callers).unwrap_or_default().iter().map(|at| format!("+{at:x}")).collect();
                    listing::look(&format!("{}.{} {what}\ncalled from {}", self.number, self.calls, from.join(" < ")), &bytes);
                    // Its buffers whole, as they are behind it.
                    let names: String = self.program.as_ref().map(|(_, p)| p.names()).unwrap_or_default().split_whitespace().collect::<Vec<_>>().join("+");
                    for stage in &plan.stages {
                        for (letter, runs) in [("t", &stage.srvs), ("u", &stage.uavs)] {
                            for (_, v) in runs.iter().flat_map(|run| &run.views) {
                                let Some(i) = roots.table_at(v.slot) else { continue };
                                let record = self.cell(n, i, v.entry).record;
                                if let Some((address, len)) = r.views.bytes_shown(record)
                                    && let Some((buffer, at)) = r.space.place(address)
                                {
                                    listing::keep(&list, &r.device, format!("-{names}-{letter}{}.{}.buf", v.slot, v.entry), buffer, at, len);
                                }
                            }
                        }
                    }
                }
            }
            let place = from.and_then(|(kind, address)| r.space.place(r.space.title_address(address)).map(|(b, at)| (kind, b, at)));
            listing::say(self.number, self.calls, what, &list, place, counted);
        }
        self.calls += 1;
    }

    /// Writes down what is neither a draw nor a dispatch.
    fn note(&mut self, what: impl FnOnce() -> String) {
        // (A build or an unpacking can be told of before its list is open: written down without one, it broke that very build.)
        if listing::on() && self.open.is_some() {
            let list = self.list();
            // SAFETY: the list that is open.
            unsafe { listing::say(self.number, self.calls, format!("- {:x} {}", self.ctx, what()), &list, None, None) };
            self.calls += 1;
        }
    }

    /// Has it logged when the call just recorded writes a texture somebody watches ([`listing::watches`]), or names one by its number alone.
    ///
    /// # Safety
    /// As [`Self::draw`].
    unsafe fn tell_of_writes(&mut self, pipe: Pipe, made: &Made, call: &str) {
        let mut all: Vec<(u32, String)> = Vec::new();
        if pipe == Pipe::Graphics {
            all.extend(self.bound.iter().map(|b| (b.tex.id, "drawn into".to_owned())));
        }
        // SAFETY: the caller's.
        unsafe {
            let Some(roots) = pipe.roots(self.ctx) else { return };
            let n = usize::from(pipe != Pipe::Graphics);
            let plan = made.plan.clone();
            let views = plan.stages.iter().flat_map(|s| &s.uavs).flat_map(|run| &run.views).map(|(_, v)| (v.slot, v.entry, "u"));
            for (slot, entry, how) in views.chain(plan.slot_entries.iter().map(|&(slot, entry)| (slot, entry, "n"))) {
                let says = self.of_entry(n, &roots, slot, entry);
                let number = says.strip_prefix("tex").and_then(|t| t.split(|c: char| !c.is_ascii_digit()).next()?.parse().ok());
                all.extend(number.map(|id| (id, format!("{how}{slot}.{entry}"))));
            }
        }
        let names = || self.program.as_ref().map_or_else(|| "?".to_owned(), |(_, p)| p.names());
        for (id, how) in all.iter().filter(|(id, _)| listing::watched(*id)) {
            tracing::info!("PC renderer: watched: tex{id} {how} in frame {} by {} {call} (list {})", self.r.space.frames(), names(), self.number);
        }
    }

    /// What an entry of a table shows, for people.
    unsafe fn of_entry(&mut self, n: usize, roots: &Roots, slot: u8, entry: u32) -> String {
        let Some(i) = roots.table_at(slot) else { return "no table".into() };
        // SAFETY: the caller's: the record is the engine's, bound now.
        unsafe {
            let c = self.cell(n, i, entry);
            let mut says = self.r.of_record(c.record);
            // (What our slot really shows, where that is not what the record says.)
            if let Some(shown) = self.r.views.shown(c.slot)
                && !says.starts_with(&shown)
            {
                says.push_str(&format!("~{shown}"));
            }
            let view = match self.r.views.read(c.record) {
                Some(Says::Shader { resource, desc }) => Some((resource.object, desc, false)),
                Some(Says::Unordered { resource, desc }) => Some((resource.object, desc, true)),
                Some(Says::Placed { unordered, resource, desc }) if resource[0] != D3D12_RESOURCE_DIMENSION_BUFFER.0 as u32 => {
                    let address = u64::from(desc[10]) | u64::from(desc[11]) << 32;
                    let object = self.r.textures.target_at(address).or_else(|| self.r.textures.copied_at(address));
                    object.map(|o| (o, desc[..10].try_into().ok(), unordered))
                }
                _ => None,
            };
            if let Some((object, words, unordered)) = view
                && let Some(t) = self.r.textures.get(object)
                && let Some((_, part)) = t.view(words.as_ref(), unordered)
            {
                says.push_str(&self.tracker.amiss(&t, &part, unordered));
            }
            says
        }
    }

    /// The program of an object of the engine's API. The recorder holds it until the next one is asked for or the segment ends; nobody keeps what
    /// this gives longer than that (another count of it would be another line the threads fight over, see [`Self::shared`]).
    fn program_of<'a>(&mut self, object: usize) -> Option<&'a Program> {
        // SAFETY: as said: `self.program` holds it meanwhile.
        let of = |p: &Arc<Program>| unsafe { &*Arc::as_ptr(p) };
        if object == 0 {
            self.r.counts.not_made.fetch_add(1, Relaxed);
            return None;
        }
        if let Some((o, p)) = &self.program
            && *o == object
        {
            return Some(of(p));
        }
        match self.r.programs.of(object) {
            Some(p) => {
                let (_, p) = self.program.insert((object, p));
                Some(of(p))
            }
            None => {
                self.r.why("a pipeline object nobody described");
                None
            }
        }
    }

    /// The pipeline of the next draw, and its quad mask. (For how long: see [`Self::program_of`].)
    unsafe fn graphics_program<'a>(&mut self, bits: u64) -> Option<(&'a Made, u32)> {
        // SAFETY: the caller's.
        unsafe {
            let r = self.shared();
            let object = r.engine.graphics_pipeline(self.ctx, bits, self.object);
            self.object = object;
            if object == 0 {
                self.program_of(0)?;
            }
            if ctx!(self, at::PIPELINE_WAIT, u8) == 1 {
                // The engine waits here for its own thread that makes the object.
                while get::<i8>(object + 0x1d) >= 0 && ctx!(self, at::PIPELINE_WAIT, u8) != 0 {
                    std::thread::yield_now();
                }
            }
            let p = self.program_of(get::<usize>(object + 0x38))?;
            let quad = engine::quad_pixels(ctx!(self, at::QUAD_MASK), p.samples, p.sample_mask);
            if quad == Some(0) {
                r.counts.masked.fetch_add(1, Relaxed);
                return None;
            }
            let made = r.programs.ready(p, quad.is_some())?;
            Some((made, quad.unwrap_or(0xf)))
        }
    }

    /// Binds the context's targets, in their layouts.
    pub(crate) unsafe fn bind_targets(&mut self, list: &ID3D12GraphicsCommandList7) -> Result<(), String> {
        let r = self.shared();
        let count = ctx!(self, at::TARGET_COUNT, u32).min(8);
        let mut views = [0usize; 9];
        let mut colours = 0;
        for (i, v) in views.iter_mut().enumerate().take(count as usize) {
            *v = ctx!(self, at::TARGETS + 8 * i);
            if *v == 0 {
                break;
            }
            colours += 1;
        }
        views[8] = ctx!(self, at::DEPTH);
        if self.targets_of != Some((views, colours)) {
            self.targets_of = None;
            self.targets.room();
            self.bound.clear();
            let mut handles = [D3D12_CPU_DESCRIPTOR_HANDLE::default(); 8];
            for (i, h) in handles.iter_mut().enumerate().take(colours as usize) {
                // SAFETY: a target view the engine has bound.
                let (tex, t) = unsafe { self.targets.get(&r.textures, views[i], false) }?;
                *h = t.at;
                self.bound.extend(t.with(&tex));
            }
            let depth = match views[8] {
                0 => None,
                v => {
                    // SAFETY: as above.
                    let (tex, t) = unsafe { self.targets.get(&r.textures, v, true) }?;
                    self.bound.extend(t.with(&tex));
                    Some(t.at)
                }
            };
            let mut slots = [0; 9];
            handles.iter().zip(&mut slots).for_each(|(h, s)| *s = h.ptr);
            slots[8] = depth.map_or(0, |h| h.ptr);
            let set = Some((self.targets.round, slots, colours));
            if self.targets_set != set {
                self.targets_set = set;
                self.let_go();
                self.end_run(3);
                // SAFETY: descriptors of our own heaps, read during the call.
                unsafe { list.OMSetRenderTargets(colours, (colours != 0).then_some(handles.as_ptr()), false, depth.as_ref().map(std::ptr::from_ref)) };
            }
            self.targets_of = Some((views, colours));
        }
        self.tracker.bind(&self.bound);
        Ok(())
    }

    /// The value the stencil is compared with or set to; none: it is no matter.
    #[inline]
    fn set_stencil(&mut self, list: &ID3D12GraphicsCommandList7, value: Option<u32>) {
        if let Some(value) = value
            && self.fixed.stencil != Some(value)
        {
            self.fixed.stencil = Some(value);
            self.end_run(11);
            // SAFETY: a plain setting on a list of ours.
            unsafe { list.OMSetStencilRef(value) };
        }
    }

    /// The viewport, scissor, factors, vertex and index buffers and the topology of a draw; the draw as the card has to make it.
    unsafe fn fixed_state(&mut self, list: &ID3D12GraphicsCommandList7, made: &Made, work: Work) -> Option<Work> {
        let r = self.shared();
        // SAFETY: the caller's; plain settings on a list of ours, with values on our stack.
        unsafe {
            let viewport: [u32; 6] = ctx!(self, at::VIEWPORT);
            if self.fixed.viewport != Some(viewport) {
                self.fixed.viewport = Some(viewport);
                self.let_go();
                self.end_run(4);
                let [x, y, w, h, from, to] = viewport.map(f32::from_bits);
                list.RSSetViewports(&[D3D12_VIEWPORT { TopLeftX: x, TopLeftY: y, Width: w, Height: h, MinDepth: from, MaxDepth: to }]);
            }
            let [x, y, w, h, ..] = viewport.map(f32::from_bits);
            let scissor = engine::scissor(ctx!(self, at::SCISSOR), [x, y, w, h]);
            if self.fixed.scissor != Some(scissor) {
                self.fixed.scissor = Some(scissor);
                self.let_go();
                self.end_run(4);
                let [left, top, right, bottom] = scissor;
                list.RSSetScissorRects(&[RECT { left, top, right, bottom }]);
            }
            let blend: [u32; 4] = ctx!(self, at::BLEND_FACTOR);
            if self.fixed.blend != Some(blend) {
                self.fixed.blend = Some(blend);
                self.let_go();
                self.end_run(4);
                list.OMSetBlendFactor(Some(&blend.map(f32::from_bits)));
            }
            let stencil: u32 = ctx!(self, at::STENCIL);
            // (One for a mesh draw goes with the draw: it may be held back.)
            let mesh = matches!(work, Work::Groups { .. } | Work::Indirect { kind: 3, .. });
            self.stencil = (!mesh || self.program.as_ref().is_none_or(|(_, p)| p.stencil)).then_some(stencil & 0xff);
            if !mesh {
                self.let_go();
                self.set_stencil(list, self.stencil);
            }
            let bounds = r.engine.depth_bounds(self.ctx).map(f32::to_bits);
            if self.fixed.bounds != Some(bounds) {
                self.fixed.bounds = Some(bounds);
                self.let_go();
                self.end_run(4);
                list.OMSetDepthBounds(f32::from_bits(bounds[0]), f32::from_bits(bounds[1]));
            }
            if let Work::Groups { .. } | Work::Indirect { kind: 3, .. } = work {
                return Some(work);
            }
            self.vertex_buffers(list);
            let topology: u8 = ctx!(self, at::TOPOLOGY);
            let (card, work) = match (topology, work) {
                (engine::RECTANGLES, w) => (4, rectangles(made.rectangles, w).or_else(|| why(&r, "rectangles drawn in a way we cannot"))?),
                (engine::FAN | engine::QUADS, Work::Vertices { count, instances, first }) => {
                    let (object, count) =
                        if topology == engine::FAN { (r.engine.fan_indices, (count * 3).saturating_sub(6)) } else { (r.engine.quad_indices, count * 6 / 4) };
                    self.index_buffer(list, get::<usize>(object));
                    (4, Work::Indices { count, instances, first: 0, base: first as i32 })
                }
                (engine::FAN | engine::QUADS, _) => why(&r, "fans or quads with indices of their own")?,
                (1..=5, w) => (i32::from(topology), w),
                _ => why(&r, &format!("topology {topology}"))?,
            };
            if self.fixed.topology != Some(card) {
                self.fixed.topology = Some(card);
                list.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY(card));
            }
            if matches!(work, Work::Indices { .. } | Work::Indirect { kind: 1, .. }) && !matches!(topology, engine::FAN | engine::QUADS) {
                self.index_buffer(list, ctx!(self, at::INDEX));
            }
            Some(work)
        }
    }

    unsafe fn index_buffer(&mut self, list: &ID3D12GraphicsCommandList7, object: usize) {
        // SAFETY: the caller's: an index buffer object of the engine's, or none.
        unsafe {
            let set = if object == 0 {
                (0, 0, false)
            } else {
                let (address, count, stride) = (get::<u64>(object + 0x38), get::<u32>(object + 8), u32::from(get::<u16>(object + 0xc)) & 0xfff);
                let address = self.r.space.title_address(address);
                self.reach("indices", address, u64::from(count) * u64::from(stride));
                (self.r.space.va(address), count * stride, stride == 4)
            };
            if self.fixed.index != Some(set) {
                self.fixed.index = Some(set);
                let view = D3D12_INDEX_BUFFER_VIEW {
                    BufferLocation: set.0,
                    SizeInBytes: set.1,
                    Format: if set.2 { DXGI_FORMAT_R32_UINT } else { DXGI_FORMAT_R16_UINT },
                };
                list.IASetIndexBuffer((set.0 != 0).then_some(&raw const view));
            }
        }
    }

    unsafe fn vertex_buffers(&mut self, list: &ID3D12GraphicsCommandList7) {
        let count = ctx!(self, at::VERTEX_COUNT, u32).min(16) as usize;
        let mut views = [D3D12_VERTEX_BUFFER_VIEW::default(); 16];
        let mut n = 0;
        for i in 0..count {
            let object: usize = ctx!(self, at::VERTEX + 8 * i);
            // (Places with nothing in them are left out and the rest moves up, as the engine does it.)
            if object == 0 {
                continue;
            }
            let place: u64 = ctx!(self, at::VERTEX_PLACE + 8 * i);
            let (offset, step) = (place >> 32, place as u32);
            // SAFETY: the caller's: a vertex buffer object of the engine's.
            let (address, elements, stride) =
                unsafe { (get::<u64>(object + 0x38), get::<u32>(object + 8), u32::from(get::<u16>(object + 0xc)) & 0xfff) };
            let bytes = u64::from(stride) * u64::from(elements);
            let address = self.r.space.title_address(address) + offset;
            self.reach("vertices", address, bytes.saturating_sub(offset).max(1));
            views[n] = D3D12_VERTEX_BUFFER_VIEW {
                BufferLocation: self.r.space.va(address),
                SizeInBytes: bytes.saturating_sub(offset) as u32,
                StrideInBytes: step,
            };
            n += 1;
        }
        if self.vertices != views[..n] {
            self.vertices.clear();
            self.vertices.extend_from_slice(&views[..n]);
            // (What lies in places behind them is not read.)
            if n != 0 {
                // SAFETY: views on our stack.
                unsafe { list.IASetVertexBuffers(0, Some(&views[..n])) };
            }
        }
    }

    /// Whatever comes next does not belong to the run.
    #[inline]
    fn end_run(&self, why: u8) {
        if self.run_open.replace(false) {
            self.ended.set(why);
        }
    }

    /// The raw view of the buffer an address of the card's lies in, and how far in.
    fn window(&mut self, va: u64) -> Option<(u32, u32)> {
        if let Some(w) = self.windows.iter().find(|w| w[0] <= va && va < w[1]) {
            return Some((w[2] as u32, (va - w[0]) as u32));
        }
        let r = self.shared();
        let made = r.windows.find(va, |n| {
            let own = [&r.views.tables, &r.nothing].into_iter().find(|m| va.wrapping_sub(m.va) < m.bytes).map(|m| (&m.resource, m.va, m.bytes));
            let (buffer, from, bytes) = r.space.buffer_at(va).or(own)?;
            // (Each view goes on behind the stretch it is found for: whoever reads from there on finds at least as much again.)
            let first = (va - from) / runs::EACH * runs::EACH;
            Some([from + first, from + bytes.min(first + runs::EACH), r.views.window(n, buffer, first, bytes)?.into()])
        })?;
        self.windows.push(made);
        Some((made[2] as u32, (va - made[0]) as u32))
    }

    /// Fills a row with what the usual plan has just worked out for it. `false`: something lies where we cannot say.
    fn fill(&mut self, rows: &runs::Rows, row: &mut [u32]) -> bool {
        let r = self.shared();
        row[..rows.words as usize].copy_from_slice(&self.said[..rows.words as usize]);
        for &(at, from) in &rows.from {
            let at = at as usize;
            match from {
                runs::From::View { param, on } => row[at] = r.views.place_of(self.sets[ROW].values[param as usize]) + on,
                runs::From::Address { param } => {
                    let va = self.sets[ROW].values[param as usize];
                    let Some((view, on)) = self.window(if va == 0 { r.nothing.va } else { va }) else {
                        r.joined.counts.nowhere.fetch_add(1, Relaxed);
                        return false;
                    };
                    (row[at], row[at + 1]) = (view, on);
                }
            }
        }
        true
    }

    /// Draws a mesh with others in one call ([`runs`]): behind the last one if nothing came between, else as the first of a run. `false`: it has to go by itself,
    /// and nothing is changed but what is the same for it.
    ///
    /// # Safety
    /// See [`Self::draw`]; the targets and the fixed state are set.
    unsafe fn join(&mut self, list: &ID3D12GraphicsCommandList7, made: &Made, quad: u32, work: Work) -> bool {
        let r = self.shared();
        let Some(((twin, rows), there)) = r.programs.twin(made) else { return false };
        if !there {
            r.joined.counts.unmade.fetch_add(1, Relaxed);
            return false;
        }
        let far = |p: &Program| matches!(work, Work::Indirect { .. }) && waits_for_windows() && p.draws_far_windows();
        if self.program.as_ref().is_none_or(|(_, p)| created::waits(p.mesh()) || far(p)) {
            return false;
        }
        // SAFETY: the caller's, all the way down.
        unsafe {
            let Some(roots) = Pipe::Graphics.roots(self.ctx) else { return false };
            for i in 0..4 {
                self.table(Pipe::Graphics, 0, i, &roots);
            }
            // What the usual form of the mesh program would have set.
            let whose = Arc::as_ptr(&made.plan) as usize;
            if self.sets[ROW].signature != whose {
                self.sets[ROW].anew(whose);
            }
            self.into = ROW;
            self.stage(list, Pipe::Graphics, 0, &roots, &made.plan, &made.plan.stages[0], quad);
            self.into = 0;
            let mut row = [0u32; 2 * runs::MOST];
            if !self.fill(rows, &mut row) {
                return false;
            }
            let mut pixel = (0, 0);
            if let (Some(p), Some(stage)) = (&rows.pixel, made.plan.stages.get(1)) {
                self.into = ROW;
                self.seen = rows.seen.as_deref().map(std::ptr::from_ref);
                self.stage(list, Pipe::Graphics, 0, &roots, &made.plan, stage, quad);
                self.seen = None;
                self.into = 0;
                let own = &mut row[rows.row as usize / 4..];
                if !self.fill(p, own) {
                    return false;
                }
                let of = if runs::pixels() {
                    0
                } else {
                    let mut of = std::collections::hash_map::DefaultHasher::new();
                    std::hash::Hash::hash(&own[..p.row as usize / 4], &mut of);
                    std::hash::Hasher::finish(&of)
                };
                pixel = (p.row, of);
            }
            let groups = match work {
                Work::Groups { count } => runs::Groups::Said(count),
                Work::Indirect { address, .. } => {
                    let address = r.space.title_address(address);
                    self.reach("arguments of the card's", address, 20);
                    let Some((view, on)) = self.window(r.space.va(address)) else {
                        r.joined.counts.nowhere.fetch_add(1, Relaxed);
                        return false;
                    };
                    runs::Groups::At(view, on)
                }
                _ => return false,
            };
            if self.at_run.room.is_none() {
                match runs::Room::new(&r.device) {
                    Ok(room) => self.at_run.room = Some(room),
                    Err(why) => {
                        r.why(&why);
                        return false;
                    }
                }
            }
            let (Some(_), Some(signature)) = (twin.state(), twin.signature.as_ref()) else { return false };
            // (Where it may change places with its neighbours it is held back with them, and only what it takes is worked out here.)
            let rule = self.may_wait(&twin.plan);
            if rule.is_some() {
                if self.sets[HELD].signature != signature.as_raw() as usize {
                    self.sets[HELD].anew(signature.as_raw() as usize);
                }
                self.into = HELD;
            } else {
                self.let_go();
                self.set_stencil(list, self.stencil);
                self.signed(list, twin, signature);
            }
            for stage in &twin.plan.stages[1..] {
                // (With the usual plan, as the mesh program above: a table has words for one plan at a time, and others for each draw would end the run.)
                self.seen = rows.seen.as_deref().map(std::ptr::from_ref);
                self.stage(list, Pipe::Graphics, 0, &roots, &made.plan, stage, quad);
                self.seen = None;
            }
            self.into = 0;
            // (What both programs read is known now, and so what has to be waited for: by this draw, not by those held back before it.)
            if self.tracker.waits() {
                self.let_go();
                self.tracker.emit_said(list);
                self.end_run(6);
                self.stretch_open.set(false);
            }
            let bytes = rows.row + pixel.0;
            let (at, to) = self.room(u64::from(bytes), 16);
            to.copy_from_nonoverlapping(row.as_ptr(), bytes as usize / 4);
            let draw = sorted::Draw::new(Arc::as_ptr(twin), signature.as_raw() as usize, self.stencil, (rows.row, at), pixel, groups);
            if let Some(rule) = rule {
                if self.held.is_done(rule) {
                    self.let_go();
                }
                let set = &self.sets[HELD];
                let words = |param| set.blocks.iter().position(|b| b.0 == param).map(|n| &set.words[n][..set.blocks[n].1 as usize]);
                self.held.take(rule, draw, &twin.plan.stages[1..], |param| set.values[param as usize], words);
                return true;
            }
            self.draw_joined(list, &draw);
        }
        true
    }

    /// Whether a draw with this plan may wait for others and change places with them: its rule.
    #[inline]
    fn may_wait(&self, plan: &Plan) -> Option<u64> {
        if sorted::most() == 0 {
            return None;
        }
        let rule = self.program.as_ref().and_then(|(_, p)| p.rule)?;
        sorted::only_reads(plan).then_some(rule)
    }

    /// Tells the list of the draws held back, those of one pipeline together. Whatever else goes into the list, and whatever changes what they are drawn
    /// with beside their pipelines and arguments, has this done first.
    #[inline]
    fn let_go(&mut self) {
        if !self.held.is_empty() {
            self.let_all_go();
        }
    }

    fn let_all_go(&mut self) {
        let mut held = std::mem::take(&mut self.held);
        let list = self.bare();
        let now = self.state;
        // SAFETY: twins live as long as the pipelines do.
        held.sort(|twin| unsafe { (*twin).state() }.is_some_and(|s| s.as_raw() as usize == now), self.sets[0].signature);
        for &n in &held.order {
            let d = &held.draws[n as usize & 0xff];
            // SAFETY: twins live as long as the pipelines do; the list is the one that was open when the draw came ([`Self::end`]); arguments for the twin's own
            // root signature, worked out for it.
            unsafe {
                let twin = &*d.twin;
                let Some(signature) = twin.signature.as_ref() else { continue };
                self.set_stencil(&list, d.stencil);
                self.signed(&list, twin, signature);
                for &(param, kind, value) in &held.arguments[d.arguments.0 as usize..d.arguments.1 as usize] {
                    self.set(&list, 0, param, kind, value);
                }
                let words = &held.words[d.words.0 as usize..d.words.1 as usize];
                if !words.is_empty() && !self.sets[0].has(d.words_at, words) {
                    self.end_run(10);
                    list.SetGraphicsRoot32BitConstants(d.words_at, words.len() as u32, words.as_ptr().cast(), 0);
                }
                self.draw_joined(&list, d);
            }
        }
        let c = &self.shared().joined.counts;
        c.held.fetch_add(held.draws.len() as u64, Relaxed);
        c.let_go.fetch_add(1, Relaxed);
        held.clear();
        self.held = held;
    }

    /// The root signature of a joined draw, and what a frame has once.
    ///
    /// # Safety
    /// A list of ours, and the twin's own signature.
    unsafe fn signed(&mut self, list: &ID3D12GraphicsCommandList7, twin: &Made, signature: &ID3D12RootSignature) {
        if self.sets[0].signature != signature.as_raw() as usize {
            self.sets[0].anew(signature.as_raw() as usize);
            self.end_run(5);
            // SAFETY: the caller's.
            unsafe { list.SetGraphicsRootSignature(signature) };
        }
        if let Some(param) = twin.plan.system
            && !self.sets[0].system
        {
            self.sets[0].system = true;
            let value = self.shared().views.card(SYSTEM).ptr;
            self.set(list, 0, param, Kind::Views, value);
        }
    }

    /// A draw whose arguments are set goes into the run that is open, or begins one.
    ///
    /// # Safety
    /// See [`Self::draw`]; its row is written, and what it reads was waited for.
    unsafe fn draw_joined(&mut self, list: &ID3D12GraphicsCommandList7, d: &sorted::Draw) {
        let r = self.shared();
        // SAFETY: the caller's; twins live as long as the pipelines do.
        unsafe {
            let twin = &*d.twin;
            let whose = d.twin as usize;
            let (Some(state), Some(param)) = (twin.state(), twin.plan.stages[0].run) else { return };
            if !self.stretch_open.get() || self.at_run.full() && !(self.run_open.get() && self.at_run.fits(whose, d.pixel.1)) {
                let (at, to) = self.room(runs::LIST, 16);
                self.at_run.begins(to);
                let room = self.at_run.room.as_ref().map_or(0, |room| room.va);
                r.joined.prepare(list, (&r.views.tables.resource, r.views.tables.va), at, room);
                r.joined.counts.stretches.fetch_add(1, Relaxed);
                // (It took the place of the pipeline and of the arguments of dispatches.)
                self.state = 0;
                self.sets[1] = Set::default();
                self.end_run(7);
                self.stretch_open.set(true);
            }
            if self.state != state.as_raw() as usize {
                self.state = state.as_raw() as usize;
                self.end_run(8);
                twin.set(list);
            }
            if !(self.run_open.get() && self.at_run.fits(whose, d.pixel.1)) {
                let head = self.room(runs::HEAD, 16);
                let at = self.at_run.run((whose, d.pixel.1), (d.row, d.pixel.0), head);
                let Some(room) = self.at_run.room.as_ref() else { return };
                list.SetGraphicsRootShaderResourceView(param, room.va + at + runs::SUMS);
                if let Some(param) = twin.plan.stages.get(1).and_then(|s| s.run) {
                    list.SetGraphicsRootShaderResourceView(param, room.va + at + runs::ROWS + u64::from(d.row) * runs::DRAWS as u64);
                }
                list.ExecuteIndirect(&r.signatures[3], 1, &room.buffer, at, None, 0);
                r.joined.counts.runs.fetch_add(1, Relaxed);
                r.joined.counts.ends[usize::from(self.ended.replace(2))].fetch_add(1, Relaxed);
                self.tally.indirect += 1;
                self.run_open.set(true);
            }
            self.at_run.draw(d.at, d.groups);
            r.joined.counts.draws.fetch_add(1, Relaxed);
        }
    }

    /// Sets a pipeline, its root signature and everything its plan names. `false`: it cannot run.
    unsafe fn arguments(&mut self, list: &ID3D12GraphicsCommandList7, pipe: Pipe, made: &Made, quad: u32) -> bool {
        let (Some(state), Some(signature)) = (made.state(), made.signature.as_ref()) else { return false };
        let n = usize::from(pipe != Pipe::Graphics);
        // SAFETY: the caller's.
        let Some(roots) = (unsafe { pipe.roots(self.ctx) }) else {
            self.r.why("a draw or dispatch without the engine's layout");
            return false;
        };
        for i in 0..4 {
            // SAFETY: the caller's.
            unsafe { self.table(pipe, n, i, &roots) };
        }
        // SAFETY: the caller's.
        if self.r.rays.waits() && unsafe { self.traces_unbuilt(n, &roots, &made.plan) } {
            return false;
        }
        // SAFETY: objects that live as long as the pipelines do; a list of ours.
        unsafe {
            if self.state != state.as_raw() as usize {
                self.state = state.as_raw() as usize;
                made.set(&list);
            }
            if self.sets[n].signature != signature.as_raw() as usize {
                self.sets[n].anew(signature.as_raw() as usize);
                if n == 0 { list.SetGraphicsRootSignature(signature) } else { list.SetComputeRootSignature(signature) }
            }
        }
        let plan = &made.plan;
        if let Some(param) = plan.system
            && !self.sets[n].system
        {
            self.sets[n].system = true;
            let value = self.r.views.card(SYSTEM).ptr;
            self.set(list, n, param, Kind::Views, value);
        }
        for stage in &plan.stages {
            // SAFETY: the caller's.
            unsafe { self.stage(list, pipe, n, &roots, plan, stage, quad) };
        }
        true
    }

    /// Where the arguments of a draw or a dispatch are kept now.
    #[inline]
    fn to(&self, n: usize) -> usize {
        if n == 0 { self.into } else { n }
    }

    #[inline]
    fn set(&mut self, list: &ID3D12GraphicsCommandList7, n: usize, param: u32, kind: Kind, value: u64) {
        let to = self.to(n);
        self.sets[to].from[param as usize] = NOWHERE;
        self.sets[to].runs[param as usize].0 = 0;
        let was = &mut self.sets[to].values[param as usize];
        if *was == value {
            return;
        }
        *was = value;
        if to >= ROW {
            return;
        }
        self.end_run(9);
        if matches!(kind, Kind::Unordered) {
            self.r.space.card_writes_at(value);
        }
        let handle = D3D12_GPU_DESCRIPTOR_HANDLE { ptr: value };
        // SAFETY: a parameter of the root signature in place, of this kind (the plan is made with it), and a value for it.
        unsafe {
            match (n, kind) {
                (0, Kind::Constants) => list.SetGraphicsRootConstantBufferView(param, value),
                (0, Kind::Shader) => list.SetGraphicsRootShaderResourceView(param, value),
                (0, Kind::Unordered) => list.SetGraphicsRootUnorderedAccessView(param, value),
                (0, Kind::Views) => list.SetGraphicsRootDescriptorTable(param, handle),
                (_, Kind::Constants) => list.SetComputeRootConstantBufferView(param, value),
                (_, Kind::Shader) => list.SetComputeRootShaderResourceView(param, value),
                (_, Kind::Unordered) => list.SetComputeRootUnorderedAccessView(param, value),
                (_, Kind::Views) => list.SetComputeRootDescriptorTable(param, handle),
            }
        }
    }

    /// Brings table `i` of a pipe up to date: a ready one of the engine's, or the entries of what is bound to the engine's slots now.
    unsafe fn table(&mut self, pipe: Pipe, n: usize, i: usize, roots: &Roots) {
        let Some(layout) = roots.layout(i) else {
            self.tables[n][i] = Table { dirty: true, run: NONE, ..Default::default() };
            return;
        };
        let ready: u64 = ctx!(self, pipe.values().0 + 8 * i);
        let r = self.shared();
        let t = &mut self.tables[n][i];
        if !t.dirty && t.stamp != 0 && t.layout == layout.address() && t.ready == ready {
            return;
        }
        let turned = r.views.turned();
        if ready == 0 && t.ready == 0 && t.layout == layout.address() && t.stamp != 0 && t.run == NONE && !t.cells.is_empty() && t.turned == turned && keeps() != 0 {
            t.dirty = false;
            // SAFETY: the caller's; a layout of the engine's.
            unsafe { self.table_again(pipe, n, i, layout) };
            return;
        }
        (t.dirty, t.layout, t.ready, t.turned) = (false, layout.address(), ready, turned);
        t.words.clear();
        t.cells.clear();
        if ready != 0 {
            // SAFETY: variables of the engine's.
            let (first, delta) = unsafe { (get::<u64>(r.engine.views), get::<u64>(r.engine.views_delta)) };
            let slot = ready.wrapping_sub(delta).wrapping_sub(first) / 32;
            if slot < u64::from(TITLE) {
                (t.run, t.stamp) = (slot as u32, 1 << 40 | slot);
                self.tally.ready += 1;
                return;
            }
            r.why("a ready table outside the engine's heap");
        }
        self.stamps += 1;
        let since = self.stamps;
        (t.run, t.stamp) = (NONE, 2 << 40 | self.stamps);
        // SAFETY: the caller's; a layout of the engine's.
        unsafe {
            let size = layout.size();
            t.cells.resize(size as usize, Cell { since, ..EMPTY });
            t.said.resize(t.said.len().max(size as usize), [0; 4]);
            if ready != 0 {
                return;
            }
            let (counts, mut lines) = layout.lines();
            for (kind, count) in counts.into_iter().enumerate() {
                for line in lines.by_ref().take(count) {
                    let record = r.engine.record(self.ctx, pipe, kind, line);
                    if let Some(c) = t.cells.get_mut(line.entry as usize) {
                        *c = Cell { record, known: false, since, ..EMPTY };
                    }
                }
            }
        }
        self.tally.tables += 1;
    }

    /// The same table with something bound anew: only what is another view now is looked up again. (The engine says "table 1" and means one constant buffer
    /// of ten entries, nearly always.) A record made for a draw is the same if its words are, wherever it lies.
    unsafe fn table_again(&mut self, pipe: Pipe, n: usize, i: usize, layout: TableLayout) {
        let r = self.shared();
        let since = self.stamps + 1;
        let mut others = 0;
        let mut kept = 0;
        // SAFETY: the caller's; a layout of the engine's.
        unsafe {
            // (Where the engine's own records begin, asked once and not for each entry.)
            let first = get::<u64>(r.engine.views);
            let own = |record: u64| record.wrapping_sub(first) < 32 * u64::from(TITLE);
            let checks = keeps() == 2;
            let (counts, mut lines) = layout.lines();
            for (kind, count) in counts.into_iter().enumerate() {
                for line in lines.by_ref().take(count) {
                    let record = r.engine.record(self.ctx, pipe, kind, line);
                    let t = &mut self.tables[n][i];
                    let e = line.entry as usize;
                    let Some(c) = t.cells.get_mut(e) else { continue };
                    let same = if !c.known {
                        // (Nobody asked for it, so nothing was made with it.)
                        c.record = record;
                        continue;
                    } else if record == 0 || c.record == 0 {
                        c.record == record
                    } else if own(record) {
                        c.record == record && {
                            let slot = r.views.of(((record - first) / 32) as u32);
                            c.slot == slot && c.va == r.views.va(slot)
                        }
                    } else {
                        t.said[e] == get::<[u64; 4]>(record as usize) && !own(c.record)
                    };
                    if !same {
                        *c = Cell { record, known: false, since, ..EMPTY };
                        others += 1;
                        continue;
                    }
                    c.record = record;
                    kept += 1;
                    if checks && record != 0 && !own(record) {
                        let was = *c;
                        let now = self.look_up(record, |_| {});
                        // (Its slot may have given it an address since.)
                        if was.short != now.short || now.va != 0 && was.va != now.va {
                            r.why_of("an entry was kept that is another now", || format!("{was:x?} {now:x?} {}", r.of_record(record)));
                        }
                    }
                }
            }
        }
        self.tally.cells_kept += kept;
        self.tally.cells_new += others;
        if others == 0 {
            self.tally.tables_same += 1;
            return;
        }
        self.stamps += 1;
        let t = &mut self.tables[n][i];
        t.stamp = 2 << 40 | self.stamps;
        if keeps() == 0 {
            t.words.clear();
        }
        self.tally.tables += 1;
    }

    /// The persistent place of a record of the engine's, if it has one.
    fn persistent(&self, record: u64) -> Option<u32> {
        persistent_place(&self.r, record)
    }

    /// The entry of a table, looked up.
    #[inline]
    unsafe fn cell(&mut self, n: usize, i: usize, entry: u32) -> Cell {
        // SAFETY: the caller's.
        unsafe { self.cell_for_slot(n, i, entry, |_| {}) }
    }

    /// Hand the decoded buffer directly to this lookup's caller. A known
    /// cell has no such buffer, even if the same record address is reused.
    #[inline]
    unsafe fn cell_for_slot(&mut self, n: usize, i: usize, entry: u32, decoded: impl FnOnce(DrawBuffer)) -> Cell {
        let t = &self.tables[n][i];
        if t.run != NONE {
            let place = t.run + entry;
            if place >= TITLE {
                return EMPTY;
            }
            // SAFETY: a variable of the engine's.
            let record = unsafe { get::<u64>(self.r.engine.views) } + 32 * u64::from(place);
            let slot = self.r.views.of(place);
            return Cell { record, slot, short: 0, va: self.r.views.va(slot), known: true, since: t.stamp };
        }
        let Some(&c) = t.cells.get(entry as usize) else { return EMPTY };
        if c.known {
            return c;
        }
        // SAFETY: the caller's: a record the engine wrote.
        let said = if c.record == 0 || persistent_in(&self.r, c.record) { [0; 4] } else { unsafe { get::<[u64; 4]>(c.record as usize) } };
        // SAFETY: as above.
        let c = Cell { since: c.since, ..unsafe { self.look_up(c.record, decoded) } };
        let t = &mut self.tables[n][i];
        t.cells[entry as usize] = c;
        t.said[entry as usize] = said;
        c
    }

    unsafe fn look_up(&mut self, record: u64, decoded: impl FnOnce(DrawBuffer)) -> Cell {
        if record == 0 {
            return EMPTY;
        }
        let r = self.shared();
        if let Some(place) = self.persistent(record) {
            let slot = r.views.of(place);
            return Cell { record, slot, short: 0, va: r.views.va(slot), ..EMPTY };
        }
        // Made for this draw. Constants stand whole in their record.
        // SAFETY: the caller's: 32 bytes the engine wrote.
        let constants = unsafe { Views::constants_at(record) };
        // (The engine's view of no constants: it has no bytes, so no address either. The first of the title's addresses is one that the programs could name,
        // and nothing ever lies there: an RX 6800 does not come back from a read of it.)
        if let Some((0, _) | (_, 0)) = constants {
            return Cell { record, slot: NONE, short: 0, va: 0, ..EMPTY };
        }
        // (Three of four such records say what another of the list has said, and a view of its own for each cost 5 ms a frame.)
        // SAFETY: as above.
        if constants.is_none()
            && let Some(&known) = self.known.get(&unsafe { get::<[u64; 4]>(record as usize) })
        {
            self.tally.views_again += 1;
            if keeps() == 2 {
                // SAFETY: as above.
                let now = unsafe { r.views.raw_bytes_at(record) }.map(|(address, len)| {
                    let address = r.space.title_address(address);
                    (if address % 16 == 0 { r.space.short(address, len).map_or(0, short_word) } else { 0 }, r.space.va(address))
                });
                if now.is_some_and(|now| now != (known.short, known.va)) {
                    r.why_of("a view was used again that is another now", || format!("{known:x?} {now:x?}"));
                }
            }
            return Cell { record, ..known };
        }
        let bytes = match constants {
            Some((address, size)) => Some((address, u64::from(size))),
            // SAFETY: as above.
            None => unsafe { r.views.raw_bytes(&get::<Words>(record as usize), decoded) },
        };
        match bytes {
            Some((address, len)) => {
                let address = r.space.title_address(address);
                self.reach("a view of bytes", address, len);
                let short = if address % 16 == 0 { r.space.short(address, len).map_or(0, short_word) } else { 0 };
                if short == 0 && constants.is_some() {
                    // SAFETY: bytes the card would read.
                    if let Some((va, short)) = unsafe { self.copy_constants(address, len as u32) } {
                        return Cell { record, slot: NONE, short: short_word(short), va, ..EMPTY };
                    }
                    r.why_of("constants of a draw the programs cannot name", || format!("{len} bytes at {address:#x}"));
                }
                let c = Cell { record, slot: NONE, short, va: r.space.va(address), ..EMPTY };
                if constants.is_none() && c.va != 0 && keeps() != 0 {
                    // SAFETY: as above.
                    self.known.insert(unsafe { get::<[u64; 4]>(record as usize) }, c);
                }
                c
            }
            None => Cell { record, slot: NONE, short: 0, va: 0, ..EMPTY },
        }
    }

    /// The view in the slot is about to be read, by work that may be done only once: a texture that is on its way is waited for ([`Views::bring`]).
    /// (Entries a program names itself, nearly all of them the engine's own. What it looks up by numbers of its material comes when it comes.)
    #[inline]
    fn bring(&self, slot: u32) {
        if self.r.views.is_coming(slot) {
            self.r.views.bring(slot);
        }
    }

    /// The slot with the view of an entry, made now if it is a draw's own.
    unsafe fn slot_of(&mut self, n: usize, i: usize, entry: u32) -> u32 {
        // SAFETY: the caller's.
        if self.old.is_some() && let Some(slot) = unsafe { self.slot_of_old(n, i, entry) } {
            return slot;
        }
        let mut decoded = None;
        // SAFETY: the caller's.
        let c = unsafe { self.cell_for_slot(n, i, entry, |v| decoded = Some(v)) };
        // SAFETY: both came from this lookup.
        unsafe { self.slot_of_cell(n, i, entry, c, decoded) }
    }

    /// A ready entry may borrow a different slot by the time its word is
    /// written. Only a table assembled for this draw can reuse the lookup.
    #[inline]
    unsafe fn slot_after_cell(&mut self, n: usize, i: usize, entry: u32, c: Cell, decoded: Option<DrawBuffer>) -> u32 {
        // SAFETY: the caller just looked up this entry and its optional view.
        unsafe {
            if self.tables[n][i].run != NONE || self.old.is_some() { self.slot_of(n, i, entry) } else { self.slot_of_cell(n, i, entry, c, decoded) }
        }
    }

    /// Use only the cell and optional view from this entry's current lookup.
    unsafe fn slot_of_cell(&mut self, n: usize, i: usize, entry: u32, c: Cell, decoded: Option<DrawBuffer>) -> u32 {
        if c.slot != NONE {
            return c.slot;
        }
        let slot = self.ring_slots(1);
        // SAFETY: the engine's record of this draw.
        unsafe {
            if decoded.is_some_and(|buffer| self.r.views.draw_buffer(slot, buffer)) {
                if keeps() != 0 && self.r.views.va(slot) != 0 {
                    self.known.insert(get::<[u64; 4]>(c.record as usize), Cell { record: 0, slot, va: if c.va == 0 { self.r.views.va(slot) } else { c.va }, ..c });
                }
            } else {
                match if c.record != 0 && c.va != 0 { Views::constants_at(c.record) } else { None } {
                    Some((_, size)) => {
                        let va = if c.va % 256 == 0 { c.va } else { self.beside(n, i, entry).map_or(0, |(va, _)| va) };
                        self.r.views.copied(slot, va, size);
                    }
                    None => {
                        if self.r.views.transient(slot, c.record) && keeps() != 0 {
                            self.known.insert(get::<[u64; 4]>(c.record as usize), Cell { record: 0, slot, va: if c.va == 0 { self.r.views.va(slot) } else { c.va }, ..c });
                        }
                    }
                }
            }
        }
        if let Some(cell) = self.tables[n][i].cells.get_mut(entry as usize) {
            cell.slot = slot;
            if cell.va == 0 {
                cell.va = self.r.views.va(slot);
            }
        }
        slot
    }

    /// The card's address of an entry's bytes (0: it has none).
    unsafe fn bytes_of(&mut self, n: usize, i: usize, entry: u32) -> u64 {
        // SAFETY: the caller's.
        unsafe {
            let c = self.cell(n, i, entry);
            if c.va == 0 && c.slot == NONE {
                let slot = self.slot_of(n, i, entry);
                return self.r.views.va(slot);
            }
            c.va
        }
    }

    /// How many bytes of constants an entry says it has (a constant view's most, where it is a view of another kind that says nothing of it).
    unsafe fn constants_end(&mut self, n: usize, i: usize, entry: u32) -> u32 {
        // SAFETY: the caller's: a record the engine wrote.
        unsafe {
            let record = self.cell(n, i, entry).record;
            if record == 0 {
                return 65536;
            }
            let says = Views::constants_at(record).map(|(_, size)| u64::from(size));
            says.or_else(|| self.r.views.raw_bytes_at(record).map(|(_, bytes)| bytes)).map_or(65536, |bytes| bytes.min(65536) as u32)
        }
    }

    /// The card's address of a copy of an entry's constants that begins on 256 bytes, made once a list, and their size. (Blocks of constants in
    /// the game's files begin on 16 bytes, which a card of a PC does not take as constants.) `None`: they are no constants, or have no memory.
    unsafe fn beside(&mut self, n: usize, i: usize, entry: u32) -> Option<(u64, u32)> {
        // SAFETY: the caller's: a record the engine wrote, and bytes the card would read.
        unsafe {
            let record = self.cell(n, i, entry).record;
            if record == 0 {
                return None;
            }
            let (address, size) = Views::constants_at(record)?;
            let (va, _) = self.copy_constants(self.r.space.title_address(address), size)?;
            Some((va, size.min(65536)))
        }
    }

    /// A copy of constants of the title's on a multiple of 256 bytes: its address on the card, and the short one. It serves until their memory
    /// is written again ([`Kept`]); where nobody sees that it is one of this list's, in the tables' buffer. `None`: they have no memory.
    unsafe fn copy_constants(&mut self, address: u64, size: u32) -> Option<(u64, u64)> {
        let size = size.min(65536);
        if let Some(&found) = self.beside.get(&(address, size)) {
            return Some(found);
        }
        // SAFETY: the caller's: bytes the card would read.
        if let Some(found) = unsafe { self.r.kept.get(address, size) } {
            self.beside.insert((address, size), found);
            return Some(found);
        }
        let (at, to) = self.room(u64::from(size), 256);
        let began = copied_from::ticks();
        // SAFETY: the caller's: bytes the card would read; the room is this long.
        if !unsafe { self.r.space.read(address, to.cast(), u64::from(size)) } {
            return None;
        }
        copied_from::count(self.r.space.kind_of(address), address, size, began);
        self.tally.beside += 1;
        self.tally.beside_bytes += u64::from(size);
        let t = &self.r.views.tables;
        let found = (t.va + at, t.short + at);
        self.beside.insert((address, size), found);
        Some(found)
    }

    /// `count` slots of the ring in a row.
    fn ring_slots(&mut self, count: u32) -> u32 {
        debug_assert!(count <= BLOCK);
        if self.ring.1 + count > BLOCK {
            self.ring = (self.r.views.blocks.take(), 0);
        }
        let slot = Views::ring_slot(self.ring.0, self.ring.1);
        self.ring.1 += count;
        slot
    }

    /// Room in the tables' buffer: its place there and where to write.
    fn room(&mut self, bytes: u64, align: u64) -> (u64, *mut u32) {
        debug_assert!(bytes <= PIECE);
        let mut at = self.piece.1.next_multiple_of(align);
        if at + bytes > PIECE {
            self.piece.0 = WORDS + self.r.pieces.take() * PIECE;
            at = 0;
        }
        self.piece.1 = at + bytes;
        let place = self.piece.0 + at;
        (place, (self.r.views.tables.cpu + place as usize) as *mut u32)
    }

    /// Where the words of table `i` lie in the tables' buffer, for a program that wants them so.
    ///
    /// Most programs take a word with a short address as well as a slot's number. `plan` names the entries it takes as a number only, and
    /// `halves` those it wants shown another way: a table with such an entry gets words of its own.
    unsafe fn words(&mut self, n: usize, i: usize, title_slot: u8, packed: bool, plan: &Plan, halves: &[(u8, u32)]) -> u64 {
        let r = self.shared();
        let of_table = |all: &[(u8, u32)]| -> (usize, usize) {
            let from = all.partition_point(|&(s, _)| s < title_slot);
            (from, all[from..].partition_point(|&(s, _)| s == title_slot) + from)
        };
        let ((s0, s1), (h0, h1)) = (of_table(&plan.slot_entries), of_table(halves));
        let (numbers, halves) = (&plan.slot_entries[s0..s1], &halves[h0..h1]);
        if n == 1 {
            for &(_, e) in numbers {
                // SAFETY: the caller's.
                let slot = unsafe { self.slot_of(n, i, e) };
                self.bring(slot);
            }
        }
        let run = self.tables[n][i].run;
        let special = if run != NONE {
            !halves.is_empty() || numbers.iter().any(|&(_, e)| run + e < TITLE && r.views.is_short(r.views.of(run + e)))
        } else {
            !halves.is_empty() || !numbers.is_empty()
        };
        if run != NONE && !special {
            return Views::table(run, packed);
        }
        let whose = if special { std::ptr::from_ref(plan) as usize ^ halves.as_ptr() as usize } else { 0 };
        // (A joined draw's pixel program reads few of the entries. While those are as they were, the words it had do, and it goes on with the run.)
        let count = self.tables[n][i].cells.len();
        let changes = self.stamps;
        if let Some(seen) = self.seen.filter(|_| run == NONE) {
            // SAFETY: the list lives as long as the twin the draw has ([`Self::join`]).
            let mut seen = unsafe { &*seen }.iter().filter(|e| e.0 == title_slot);
            if let Some((at, p, w, len, known)) = self.told[i]
                && (p, w, len) == (packed, whose, count)
                && seen.all(|&(_, e)| self.tables[n][i].cells.get(e as usize).is_some_and(|c| c.since <= known))
            {
                return at;
            }
        }
        let known = self.tables[n][i].words.iter().position(|w| w.packed == packed && w.whose == whose);
        if let Some(w) = known.map(|k| &self.tables[n][i].words[k])
            && (run != NONE || w.seen == self.tables[n][i].stamp)
        {
            let at = w.at;
            if self.seen.is_some() && run == NONE {
                self.told[i] = Some((at, packed, whose, count, changes));
            }
            return at;
        }
        // SAFETY: the caller's.
        unsafe {
            let last = numbers.last().into_iter().chain(halves.last()).map(|e| e.1 + 1).max().unwrap_or(0);
            let count = if run != NONE {
                self.tally.ready_copied += 1;
                let said = u32::from(get::<u16>(self.tables[n][i].layout + 8));
                if said == 0 { UNSAID.max(last) } else { said.max(last) }
            } else {
                self.tables[n][i].cells.len() as u32
            };
            // (Looked up first: a view made on the way takes room of the ring, not of the words.)
            let mut w = match known {
                Some(k) => self.tables[n][i].words.swap_remove(k),
                None => Written { packed, whose, at: 0, seen: 0, words: Vec::new() },
            };
            let again = w.words.len() == count as usize && run == NONE;
            w.words.resize(count as usize, 0);
            // (Changes are numbered through all tables; a table's stamp has a mark above its number.)
            let seen = if again { w.seen & ((1 << 40) - 1) } else { 0 };
            for e in 0..count {
                if again && self.tables[n][i].cells[e as usize].since <= seen {
                    self.tally.words_kept += 1;
                    if keeps() == 2 && halves.binary_search(&(title_slot, e)).is_err() && numbers.binary_search(&(title_slot, e)).is_err() {
                        let c = self.cell(n, i, e);
                        let (was, now) = (w.words[e as usize], if c.short != 0 { c.short } else { r.views.word(self.slot_of(n, i, e), packed) });
                        if was != now {
                            r.why_of("a word was kept that is another now", || format!("{was:#x} {now:#x} {c:x?}"));
                        }
                    }
                    continue;
                }
                let mut decoded = None;
                let c = self.cell_for_slot(n, i, e, |v| decoded = Some(v));
                let word = if halves.binary_search(&(title_slot, e)).is_ok() {
                    let twin = self.ring_slots(1);
                    if c.record != 0 && r.views.twin(twin, c.record) { r.views.slot_word(twin, packed) } else { r.views.slot_word(self.slot_after_cell(n, i, e, c, decoded), packed) }
                } else if numbers.binary_search(&(title_slot, e)).is_ok() {
                    let copy = if c.va % 256 != 0 { self.beside(n, i, e) } else { None };
                    if let Some((va, size)) = copy {
                        let slot = self.ring_slots(1);
                        r.views.copied(slot, va, size);
                        slot
                    } else {
                        r.views.slot_word(self.slot_after_cell(n, i, e, c, decoded), packed)
                    }
                } else if c.short != 0 {
                    c.short
                } else {
                    let slot = self.slot_after_cell(n, i, e, c, decoded);
                    r.views.word(slot, packed)
                };
                w.words[e as usize] = word;
            }
            let (at, to) = self.room(u64::from(count.max(1)) * 4, 16);
            std::ptr::copy_nonoverlapping(w.words.as_ptr(), to, w.words.len());
            self.tally.table_words += u64::from(count);
            let t = &mut self.tables[n][i];
            (w.at, w.seen) = (at, t.stamp);
            if self.seen.is_some() && run == NONE {
                self.told[i] = Some((at, packed, whose, w.words.len(), changes));
            }
            if t.words.len() >= VARIANTS {
                t.words.swap_remove(0);
            }
            t.words.push(w);
            at
        }
    }

    /// Sets what one program of a pipeline wants.
    #[expect(clippy::too_many_arguments, reason = "all of it is the draw's")]
    unsafe fn stage(&mut self, list: &ID3D12GraphicsCommandList7, pipe: Pipe, n: usize, roots: &Roots, plan: &Plan, stage: &StagePlan, quad: u32) {
        let r = self.shared();
        let nothing = r.nothing.va;
        let to = self.to(n);
        let (_, constants, shader, unordered) = pipe.values();
        if stage.reads_rays() {
            self.wants_rays();
        }
        // SAFETY: the caller's, all the way down.
        unsafe {
            let mut shifts = 0u32;
            for v in &stage.raw_srvs {
                let from = self.made_of(n, roots.table_at(v.slot), v.entry, RAW);
                let kept = &self.sets[to];
                if kept.stands(v.param, from) {
                    shifts |= u32::from(kept.shifts[v.param as usize]) << (2 * v.shift_index);
                    self.tally.arguments_kept += 1;
                    continue;
                }
                let va = match roots.table_at(v.slot) {
                    Some(i) => self.bytes_of(n, i, v.entry),
                    None => 0,
                };
                let shift = (va % 16 / 4) as u8;
                shifts |= u32::from(shift) << (2 * v.shift_index);
                self.set(list, n, v.param, Kind::Shader, if va == 0 { nothing } else { va & !15 });
                (self.sets[to].from[v.param as usize], self.sets[to].shifts[v.param as usize]) = (from, shift);
            }
            for v in &stage.structures {
                let at = roots.table_at(v.slot).map_or(0, |i| self.structure_of(n, i, v.entry));
                self.set(list, n, v.param, Kind::Shader, at);
                if let Some(param) = v.places {
                    let places = r.rays.beside(at).map_or(nothing, |place| r.rays.pool() + place);
                    self.set(list, n, param, Kind::Unordered, places);
                }
            }
            if let Some(param) = stage.pool {
                self.set(list, n, param, Kind::Unordered, r.rays.pool());
            }
            for v in &stage.cbvs {
                let from = self.made_of(n, roots.table_at(v.slot), v.entry, if v.bounded { BOUNDED } else { PLAIN });
                if self.sets[to].stands(v.param, from) {
                    self.tally.arguments_kept += 1;
                    if keeps() == 2
                        && !v.bounded
                        && let Some(i) = roots.table_at(v.slot)
                        && let now = self.bytes_of(n, i, v.entry)
                        && now % 256 == 0
                        && now != self.sets[to].values[v.param as usize]
                    {
                        r.why_of("constants were kept that are others now", || format!("{now:#x}, was {:#x}", self.sets[to].values[v.param as usize]));
                    }
                    continue;
                }
                let (va, copied) = match roots.table_at(v.slot) {
                    Some(i) => match self.bytes_of(n, i, v.entry) {
                        va if va % 256 == 0 => (va, None),
                        _ => self.beside(n, i, v.entry).map_or((0, None), |(va, size)| (va, Some(size))),
                    },
                    None => (0, None),
                };
                if va == 0 {
                    let c = roots.table_at(v.slot).map(|i| self.cell(n, i, v.entry)).filter(|c| c.record != 0);
                    let says = c.and_then(|c| Views::constants_at(c.record));
                    // (The engine has records that say there are none.)
                    if !matches!(says, Some((0, _) | (_, 0))) && !c.is_some_and(|c| r.engine.no_constants(c.record as usize)) {
                        r.why_of("a program's constants that are nowhere", || format!("entry {} of table {}: {:?} says {}", v.entry, v.slot, c.map(|c| (c.slot, c.short)), r.of_record(c.map_or(0, |c| c.record))));
                    }
                }
                if v.bounded {
                    let size = match roots.table_at(v.slot) {
                        Some(i) if va != 0 => copied.unwrap_or_else(|| self.constants_end(n, i, v.entry)),
                        _ => 0,
                    };
                    let slot = self.ring_slots(1);
                    let (va, size) = if size == 0 { (nothing, 256) } else { (va, size) };
                    r.views.copied(slot, va, size);
                    self.set(list, n, v.param, Kind::Views, r.views.card(slot).ptr);
                    self.sets[to].from[v.param as usize] = from;
                    continue;
                }
                self.set(list, n, v.param, Kind::Constants, if va == 0 { nothing } else { va });
                if va != 0 {
                    self.sets[to].from[v.param as usize] = from;
                }
            }
            for (all, (first, count), values, kind) in
                [(&stage.root_srvs, roots.shader, shader, Kind::Shader), (&stage.root_uavs, roots.unordered, unordered, Kind::Unordered)]
            {
                for v in all {
                    let i = v.slot.wrapping_sub(first);
                    let mut va = 0;
                    let mut from = NOWHERE;
                    if i < count {
                        let said: u64 = ctx!(self, values + 8 * usize::from(i));
                        from = MadeOf { since: said, what: if matches!(kind, Kind::Shader) { ROOT_SHADER } else { ROOT_UNORDERED } };
                        if said != 0 && keeps() != 0 && self.sets[to].stands(v.param, from) {
                            self.tally.arguments_kept += 1;
                            continue;
                        }
                        let address = r.space.title_address(said);
                        self.reach("a root address", address, 4);
                        va = r.space.va(address);
                    }
                    self.set(list, n, v.param, kind, if va == 0 { nothing } else { va });
                    if va != 0 {
                        self.sets[to].from[v.param as usize] = from;
                    }
                }
            }
            if !stage.root_cbvs.is_empty() {
                r.why("a root constant view of the title's");
                stage.root_cbvs.iter().for_each(|v| self.set(list, n, v.param, Kind::Constants, nothing));
            }
            for run in stage.srvs.iter().chain(&stage.uavs) {
                // (Work that may be done only once waits for a texture that is on its way: a dispatch asks each time.)
                let of = if n == 0 && keeps() != 0 { self.changes_of(n, roots, run) } else { None };
                let key = std::ptr::from_ref(run) as usize;
                if let Some(of) = of
                    && let kept = &self.sets[to].runs[run.param as usize]
                    && kept.0 == key
                    && kept.1 == of
                {
                    shifts |= kept.2;
                    self.tally.arguments_kept += 1;
                    continue;
                }
                let (slot, of_run) = self.run(n, roots, run, &stage.halves);
                shifts |= of_run;
                self.set(list, n, run.param, Kind::Views, r.views.card(slot).ptr);
                if let Some(of) = of {
                    self.sets[to].runs[run.param as usize] = (key, of, of_run);
                }
            }
            for s in &stage.samplers {
                // (All of them name the engine's sampler heap itself, by number.)
                if s.slot != 0xff {
                    r.why("samplers out of a table");
                }
                self.set(list, n, s.param, Kind::Views, r.views.sampler_card(s.first).ptr);
            }
            let Some(w) = &stage.words else { return };
            let mut words = [0u32; 64];
            for &(i, from) in &w.from {
                let word = match from {
                    Source::Constant { dword, .. } => ctx!(self, constants + 4 * dword as usize),
                    Source::Table { slot, packed } => match roots.table_at(slot) {
                        Some(i) => (self.words(n, i, slot, packed, plan, &stage.halves) * 8) as u32,
                        None => {
                            r.why("a program wants a table the engine's layout does not have");
                            0
                        }
                    },
                    Source::Zero => 0,
                    Source::FirstGroupX => self.first_group,
                    Source::Address { slot, entry, high } => {
                        let at = roots.table_at(slot).and_then(|i| self.structure_named(n, i, entry)).unwrap_or(0);
                        if high { (at >> 32) as u32 } else { at as u32 }
                    }
                    Source::QuadMask => quad,
                    Source::RawShifts => shifts,
                    Source::Other(what) => {
                        r.why(&format!("a program wants a word of kind {what:#x}"));
                        0
                    }
                };
                if let Some(w) = words.get_mut(i as usize) {
                    *w = word;
                }
            }
            if to == ROW {
                self.said = words;
                return;
            }
            let words = &words[..(w.count as usize).min(64)];
            match w.at {
                WordsAt::Constants { param } => {
                    if self.sets[to].has(param, words) || to == HELD {
                        return;
                    }
                    self.end_run(10);
                    if n == 0 {
                        list.SetGraphicsRoot32BitConstants(param, words.len() as u32, words.as_ptr().cast(), 0);
                    } else {
                        list.SetComputeRoot32BitConstants(param, words.len() as u32, words.as_ptr().cast(), 0);
                    }
                }
                WordsAt::View { param } => {
                    let (at, here) = self.room(256, 256);
                    std::ptr::copy_nonoverlapping(words.as_ptr(), here, words.len());
                    self.set(list, n, param, Kind::Constants, r.views.tables.va + at);
                }
            }
        }
    }

    /// Of each table the last change of an entry the run shows.
    #[inline]
    fn changes_in(&self, n: usize, roots: &Roots, run: &Run) -> [u64; 4] {
        let mut stamps = [0u64; 4];
        for (_, v) in &run.views {
            if let Some(i) = roots.table_at(v.slot) {
                stamps[i] = stamps[i].max(self.tables[n][i].since(v.entry));
            }
        }
        stamps
    }

    /// The same if that says all there is to say: nothing of it is in a ready table, which the engine fills by itself.
    #[inline]
    fn changes_of(&self, n: usize, roots: &Roots, run: &Run) -> Option<[u64; 4]> {
        let of = self.changes_in(n, roots, run);
        of.iter().all(|&s| s >> 40 != 1).then_some(of)
    }

    /// What an argument of this kind for the entry is made of; [`NOWHERE`]-like, never found again: nothing that can be told.
    #[inline]
    fn made_of(&self, n: usize, table: Option<usize>, entry: u32, kind: u32) -> MadeOf {
        let Some(i) = table.filter(|_| keeps() != 0) else { return MadeOf { since: u64::MAX, what: NONE - 1 } };
        let t = &self.tables[n][i];
        // (What is in a ready table is asked for each time: the engine fills those by itself.)
        let since = if t.run == NONE { t.since(entry) } else { 0 };
        if since == 0 || entry >= 1 << 24 {
            return MadeOf { since: u64::MAX, what: NONE - 1 };
        }
        MadeOf { since, what: entry | (i as u32) << 24 | kind }
    }

    /// The first of the slots with a run of views: the view's own where it is one, else copies in the ring. And the bits of
    /// [`Source::RawShifts`] that belong to the raw views among them: their descriptors begin on 16 bytes, the program adds the rest.
    unsafe fn run(&mut self, n: usize, roots: &Roots, run: &Run, halves: &[(u8, u32)]) -> (u32, u32) {
        let r = self.shared();
        let shift = |v: &super::plan::TableView, slot: u32| if v.shift_index < 16 { r.views.shift(slot) << (2 * v.shift_index) } else { 0 };
        // SAFETY: the caller's.
        unsafe {
            if let (1, [(0, v)]) = (run.count, &run.views[..])
                && halves.binary_search(&(v.slot, v.entry)).is_err()
            {
                return match roots.table_at(v.slot) {
                    Some(i) => {
                        let slot = self.slot_of(n, i, v.entry);
                        self.bring(slot);
                        (slot, shift(v, slot))
                    }
                    None => (NULL, 0),
                };
            }
            // (Of each table the last change of an entry this run shows: another one's is none of its.)
            let stamps = if keeps() != 0 { self.changes_in(n, roots, run) } else { [0, 1, 2, 3].map(|i| self.tables[n][i].stamp) };
            let key = (std::ptr::from_ref(run) as usize, stamps);
            if let Some(&known) = self.runs.get(&key) {
                self.tally.runs_kept += 1;
                return known;
            }
            /// Nearly all runs are shorter: those take no memory of the heap's.
            const SHORT: usize = 64;
            let (mut few, mut many);
            let from: &mut [u32] = if run.count as usize <= SHORT {
                few = [NULL; SHORT];
                &mut few[..run.count as usize]
            } else {
                many = vec![NULL; run.count as usize];
                &mut many
            };
            let mut shifts = 0;
            for (place, v) in &run.views {
                let Some(i) = roots.table_at(v.slot) else { continue };
                let mut slot = self.slot_of(n, i, v.entry);
                self.bring(slot);
                if halves.binary_search(&(v.slot, v.entry)).is_ok() {
                    let (twin, record) = (self.ring_slots(1), self.cell(n, i, v.entry).record);
                    if record != 0 && r.views.twin(twin, record) {
                        slot = twin;
                    }
                }
                if let Some(f) = from.get_mut(*place as usize) {
                    *f = slot;
                }
                shifts |= shift(v, slot);
            }
            if from.windows(2).all(|w| w[1] == w[0] + 1) {
                self.tally.runs_in_place += 1;
                self.runs.insert(key, (from[0], shifts));
                return (from[0], shifts);
            }
            if let Some(&first) = self.copies.get(&*from) {
                self.tally.runs_again += 1;
                self.runs.insert(key, (first, shifts));
                return (first, shifts);
            }
            let first = self.ring_slots(run.count);
            // Views that follow each other there too are copied in one go.
            let mut at = 0;
            while at < from.len() {
                let same = (1..from.len() - at).take_while(|&k| from[at + k] == from[at] + k as u32).count() + 1;
                r.views.copy(first + at as u32, from[at], same as u32);
                at += same;
            }
            self.tally.runs += 1;
            self.copies.insert((&*from).into(), first);
            self.runs.insert(key, (first, shifts));
            (first, shifts)
        }
    }
}

/// So many ways to write one table are kept to be brought up to date.
const VARIANTS: usize = 8;

/// Kinds of arguments ([`MadeOf::what`], above the entry and the table).
const RAW: u32 = 1 << 26;
const PLAIN: u32 = 2 << 26;
const BOUNDED: u32 = 3 << 26;
const ROOT_SHADER: u32 = 4 << 26;
const ROOT_UNORDERED: u32 = 5 << 26;

/// The persistent place of a record of the engine's, if it has one.
#[inline]
fn persistent_place(r: &Renderer, record: u64) -> Option<u32> {
    // SAFETY: a variable of the engine's.
    let first = unsafe { get::<u64>(r.engine.views) };
    let place = record.wrapping_sub(first) / 32;
    (place < u64::from(TITLE)).then_some(place as u32)
}

#[inline]
fn persistent_in(r: &Renderer, record: u64) -> bool {
    persistent_place(r, record).is_some()
}

/// `LARP_PC_KEEP_CELLS`: 0: a table the engine binds something for is looked up as a whole, as before. 2: what stays is looked up all the same, and the log
/// says where it is another (always in tests).
#[inline]
fn keeps() -> u8 {
    static KEEPS: std::sync::LazyLock<u8> = std::sync::LazyLock::new(|| {
        let usual = if cfg!(test) { 2 } else { 1 };
        std::env::var("LARP_PC_KEEP_CELLS").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(usual)
    });
    *KEEPS
}

/// `LARP_PC_RENDER_SKIP=<hash>+<hash>`: dispatches of these programs are left out (to find the one a card stops at).
fn skipped() -> &'static [String] {
    static SKIPPED: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    SKIPPED.get_or_init(|| hashes(&std::env::var("LARP_PC_RENDER_SKIP").unwrap_or_default()))
}

fn hashes(text: &str) -> Vec<String> {
    text.split(['+', ',']).map(|h| h.trim().to_ascii_lowercase()).filter(|h| h.len() == 16 && h.bytes().all(|b| b.is_ascii_hexdigit())).collect()
}

fn skips(these: &[String], names: &str) -> bool {
    these.iter().any(|hash| names.contains(hash.as_str()))
}

#[test]
fn only_the_programs_named_are_left_out() {
    let these = hashes(" 3592426E3E9142D8+b58eb3ca6ee46427, short,+");
    assert_eq!(these, ["3592426e3e9142d8", "b58eb3ca6ee46427"]);
    assert!(skips(&these, "cs=3592426e3e9142d8") && !skips(&these, "cs=741447eb077ae6d3"));
    assert!(hashes("").is_empty());
}

/// Counts why and gives nothing.
fn why<T>(r: &Renderer, why: &str) -> Option<T> {
    r.why(why);
    None
}

/// A list of rectangles as the pipeline draws them.
fn rectangles(how: Rectangles, work: Work) -> Option<Work> {
    match (how, work) {
        (Rectangles::GeometryStage, w) => Some(w),
        (Rectangles::Itself, Work::Vertices { count, instances, first }) => Some(Work::Vertices { count: 2 * count, instances, first: 2 * first }),
        _ => None,
    }
}

#[cfg(test)]
#[path = "recorder_tests.rs"]
mod tests;

/// Where the constants lay that were copied for a list, and what that took.
pub(super) mod copied_from {
    use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

    const KINDS: [&str; 4] = ["the frames' data on the card", "the frames' data the processor reads", "the title's own memory", "memory of the card"];
    /// For each kind: copies, bytes, ticks, and those that begin off 16 bytes.
    static SUMS: [[AtomicU64; 4]; 4] = [const { [const { AtomicU64::new(0) }; 4] }; 4];

    #[inline]
    pub(crate) fn ticks() -> u64 {
        // SAFETY: a counter every processor of these has.
        unsafe { std::arch::x86_64::_rdtsc() }
    }

    #[inline]
    pub(super) fn count(kind: usize, address: u64, size: u32, began: u64) {
        let more = [1, size.into(), ticks().wrapping_sub(began), u64::from(address % 16 != 0)];
        SUMS[kind].iter().zip(more).for_each(|(sum, more)| _ = sum.fetch_add(more, Relaxed));
    }

    pub(crate) fn line() -> String {
        let of = |(name, sums): (&&str, &[AtomicU64; 4])| {
            let [n, bytes, ticks, off] = std::array::from_fn(|i| sums[i].load(Relaxed));
            format!("{n} from {name} ({} bytes and {} ticks each, {off} off 16 bytes)", bytes / n.max(1), ticks / n.max(1))
        };
        format!("constants copied for a list: {}", KINDS.iter().zip(&SUMS).map(of).collect::<Vec<_>>().join(", "))
    }
}
