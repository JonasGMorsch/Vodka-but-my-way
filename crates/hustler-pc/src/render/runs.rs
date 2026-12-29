//! Neighbouring mesh draws in one call.
//!
//! An RX 6800 takes 600 ns for every mesh draw whose number of groups it reads itself, with groups or without, before it draws anything; a draw told directly
//! takes 37 (`draws_cost.rs`). The game has 6,400 of those in a frame and a third of them are empty: the card's front end is busy with the calls, its units are not.
//!
//! So draws one behind the other with one pipeline, the same targets and state, and the same values for the pixel program become one call. What the mesh program
//! reads for itself (words, places of views, addresses) goes in a **row** for each draw, and a form of the program made for that (`victory-cache/scripts/join_ms.py`,
//! a file beside the pack) finds its row by its group's number: with each run goes a list of how many groups there are up to and with each draw. The card adds
//! those up itself, just before the draws, with a small program of ours ([`Runs::prepare`]).
//!
//! The first draw of a run is recorded as a call; those that fit behind it only write a row and record nothing. The card reads all that once the list runs, which is
//! after the recorder has closed it, so nobody has to know in advance how long a run gets. Whatever else goes into the list ends the run, and what may have
//! written numbers of groups ends the stretch: the next draw has the sums made anew.
//!
//! Three of four runs used to end because the pixel program's own values were others. So it has a form too (`scripts/improve/direct/join_ps.py`, `.pixels` beside that
//! file): the mesh program hands on the draw's number, and what the pixel program reads for itself is in a second row, found by it. A wave can hold pixels of several
//! draws; the program stands in a loop that takes one draw at a time, so its constants stay the same for all lanes at work. `LARP_PC_RUNS_PIXELS=0` (live): a run ends where
//! those values change, as before (with the same programs, to compare).
//!
//! `LARP_PC_RUNS_FILE=<file>`: the programs' forms; without it there is none of this. `LARP_PC_RUNS=0` (live): off.
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex};

use windows::Win32::Graphics::Direct3D12::*;

use super::bindings::Bindings;
use super::desc::Stage;
use super::live::Live;
use super::pack::{Code, Map};
use super::plan::StagePlan;
use super::rays::own_buffer;
use crate::d3d::err;

/// Draws of a run at the most (`runs.hlsl`, `join_ms.py`).
pub(super) const DRAWS: usize = 16;
/// Runs of a stretch at the most.
pub(super) const STRETCH: usize = 256;
/// Bytes of the list of a stretch, and of a run's head, in the recorder's memory.
pub(super) const LIST: u64 = 16 + 4 * STRETCH as u64;
pub(super) const HEAD: u64 = 16 + 16 * DRAWS as u64;
/// In front of a run's rows on the card: the call's numbers, then the sums.
pub(super) const SUMS: u64 = 16;
pub(super) const ROWS: u64 = 80;
/// Bytes of a buffer one of the views is asked for ([`Windows`]).
pub(super) const EACH: u64 = 1 << 30;
/// The most words of a row.
pub(super) const MOST: usize = 128;
const CODE: &[u8] = include_bytes!("../../shaders/runs.dxil");

static ON: Live = Live::new("LARP_PC_RUNS");
static PIXELS: Live = Live::new("LARP_PC_RUNS_PIXELS");
/// Whether draws whose pixel programs have other values join.
pub(super) fn pixels() -> bool {
    PIXELS.get() != Some(0)
}
pub(super) fn on() -> bool {
    ON.get() != Some(0)
}

/// Where a word of a row comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum From {
    /// The place in the view heap of a table's view: the root parameter that has the table, and so many views on.
    View { param: u32, on: u32 },
    /// An address at a root parameter: two words, the place of a raw view of its buffer and the bytes from there.
    Address { param: u32 },
}

/// How a draw's row is filled from what its usual plan would set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Rows {
    /// Bytes.
    pub(super) row: u32,
    /// The words of `b0` it begins with.
    pub(super) words: u32,
    pub(super) from: Vec<(u32, From)>,
    /// Which entries of its tables the pixel program reads through a table's word: slot, entry. `None`: it may be any.
    pub(super) seen: Option<Box<[(u8, u32)]>>,
    /// How the pixel program's row is filled, where it has a form of its own.
    pub(super) pixel: Option<Box<Rows>>,
}

const VIEW: u32 = 0;
const ADDRESS: u32 = 1;
const CONSTANTS: u32 = 2;
const TABLE: u32 = 3;

impl Rows {
    /// `layout`: what the program reads, by register, and where in the row it looks for it. `None`: the usual plan says something else.
    fn new(b: &Bindings, plan: &StagePlan, layout: &[[u32; 3]], row: u32) -> Option<Rows> {
        let words = plan.words.as_ref().map_or(0, |w| w.count);
        let (own, shared) = b.split_srvs();
        let tables: Vec<_> = own.chunks(1).chain((!shared.is_empty()).then_some(shared)).collect();
        let mut from = Vec::with_capacity(layout.len());
        for &[what, register, at] in layout {
            let root = |views: &[super::plan::RootView]| views.iter().find(|v| u32::from(v.slot) == register).map(|v| v.param);
            let source = match what {
                VIEW => {
                    let (views, run) = tables.iter().zip(&plan.srvs).find(|(views, _)| views.iter().any(|v| u32::from(v.0) == register))?;
                    From::View { param: run.param, on: register - u32::from(views[0].0) }
                }
                ADDRESS if register < 128 => From::Address { param: root(&plan.root_srvs)? },
                ADDRESS => From::Address { param: b.raw_srvs.iter().zip(&plan.raw_srvs).find(|(s, _)| u32::from(s.register) == register)?.1.param },
                CONSTANTS if register < 128 => From::Address { param: root(&plan.root_cbvs)? },
                CONSTANTS | TABLE => {
                    let c = b.cbvs.iter().zip(&plan.cbvs).find(|(c, _)| u32::from(c.register) == register)?.1;
                    match (what, c.bounded) {
                        (CONSTANTS, false) => From::Address { param: c.param },
                        (TABLE, true) => From::View { param: c.param, on: 0 },
                        _ => return None,
                    }
                }
                _ => return None,
            };
            if at < words || at + 1 >= MOST as u32 {
                return None;
            }
            from.push((at, source));
        }
        // (All it reads has to be in the row: nothing of it is set beside that.)
        let read = plan.srvs.iter().map(|r| r.count as usize).sum::<usize>() + plan.root_srvs.len() + plan.raw_srvs.len() + plan.root_cbvs.len() + plan.cbvs.len();
        // (Tables of samplers stay with a pixel program: they are set as ever.)
        let samplers = if b.stage == Stage::Pixel { 0 } else { plan.samplers.len() };
        let others = plan.root_uavs.len() + plan.uavs.len() + plan.structures.len() + samplers;
        (read >= from.len() && others == 0 && row as usize <= 4 * MOST && row % 16 == 0).then_some(Rows { row, words, from, seen: None, pixel: None })
    }
}

/// One program's form.
struct Form {
    at: usize,
    code: usize,
    entries: usize,
    row: u32,
    /// Whether it hands the draw's number on to a pixel program.
    hands: bool,
}

/// The file with the programs' forms, which stays in it.
pub(super) struct File {
    map: Arc<Map>,
    all: HashMap<u64, Form>,
    /// What pixel programs read of their tables, from the file beside it (`.reads`, `victory-cache/scripts/ps_reads.py`).
    reads: HashMap<u64, Box<[(u8, u32)]>>,
    /// The pixel programs' forms (`.pixels`).
    pixels: Option<Box<File>>,
}

impl File {
    /// The one `LARP_PC_RUNS_FILE` names.
    pub(super) fn asked() -> Option<File> {
        let path = std::env::var("LARP_PC_RUNS_FILE").ok().filter(|p| !p.trim().is_empty())?;
        match File::open(path.trim().as_ref()) {
            Ok(f) => {
                tracing::info!("PC renderer: {} pixel programs have one too", f.pixels.as_ref().map_or(0, |p| p.all.len()));
                tracing::info!("PC renderer: {} mesh programs have a form for many draws in one call ({path})", f.all.len());
                Some(f)
            }
            Err(why) => {
                tracing::warn!("PC renderer: every mesh draw is a call of its own: {path}: {why}");
                None
            }
        }
    }

    pub(super) fn open(path: &std::path::Path) -> Result<File, String> {
        let map = Arc::new(Map::of(path)?);
        let b = map.bytes();
        let word = |at: usize| b.get(at..at + 4).map(|w| u32::from_le_bytes(w.try_into().expect("four")));
        let long = |at: usize| Some(u64::from(word(at)?) | u64::from(word(at + 4)?) << 32);
        if b.get(..8) != Some(b"RUNS1\0\0\0") {
            return Err("no file of that kind".into());
        }
        let row = |n: u32| {
            let at = 16 + 32 * n as usize;
            let f = Form { at: long(at + 8)? as usize, code: word(at + 16)? as usize, entries: word(at + 20)? as usize, row: word(at + 24)?, hands: word(at + 28)? != 0 };
            (f.at + f.code + 12 * f.entries <= b.len()).then_some((long(at)?, f))
        };
        let all = (0..word(8).unwrap_or(0)).map(row).collect::<Option<HashMap<_, _>>>().ok_or("it ends too early")?;
        let reads = std::fs::read(path.with_extension("reads")).ok().and_then(|b| reads(&b)).unwrap_or_default();
        let beside = path.with_extension("pixels");
        let pixels = if beside != path && beside.exists() { Some(Box::new(File::open(&beside)?)) } else { None };
        Ok(File { map, all, reads, pixels })
    }

    /// See [`Rows::seen`].
    pub(super) fn seen(&self, pixel: Option<u64>) -> Option<Box<[(u8, u32)]>> {
        pixel.map_or_else(|| Some(Box::default()), |hash| self.reads.get(&hash).cloned())
    }

    /// The form of pixel program `hash` behind the mesh program with form `mesh`, as [`Self::get`].
    pub(super) fn pixel(&self, mesh: u64, hash: u64, b: &Bindings, plan: &StagePlan) -> Option<(Code, Rows)> {
        self.all.get(&mesh).filter(|m| m.hands)?;
        self.pixels.as_ref()?.get(hash, b, plan)
    }

    /// The form of program `hash` whose usual one has these bindings and this plan: its code, and how its rows are filled.
    pub(super) fn get(&self, hash: u64, b: &Bindings, plan: &StagePlan) -> Option<(Code, Rows)> {
        let f = self.all.get(&hash)?;
        let words = self.map.bytes()[f.at + f.code..][..12 * f.entries].chunks(4).map(|w| u32::from_le_bytes(w.try_into().expect("four")));
        let words: Vec<u32> = words.collect();
        let layout: Vec<[u32; 3]> = words.chunks(3).map(|e| [e[0], e[1], e[2]]).collect();
        Some((Code::of(&self.map, f.at, f.code), Rows::new(b, plan, &layout, f.row)?))
    }
}

/// The entries each pixel program reads, by its hash; those that may read any are left out.
fn reads(b: &[u8]) -> Option<HashMap<u64, Box<[(u8, u32)]>>> {
    let word = |at: usize| b.get(at..at + 4).map(|w| u32::from_le_bytes(w.try_into().expect("four")));
    if b.get(..8) != Some(b"READS1\0\0") {
        return None;
    }
    let (mut all, mut at) = (HashMap::new(), 16);
    for _ in 0..word(8)? {
        let (hash, n) = (u64::from(word(at)?) | u64::from(word(at + 4)?) << 32, word(at + 8)?);
        at += 16;
        if n != u32::MAX {
            all.insert(hash, (0..n as usize).map(|i| word(at + 4 * i).map(|w| ((w >> 24) as u8, w & 0xff_ffff))).collect::<Option<_>>()?);
            at += 4 * n as usize;
        }
    }
    Some(all)
}

/// How often what was done, for the log.
#[derive(Default)]
pub(super) struct Counts {
    pub(super) draws: AtomicU64,
    pub(super) runs: AtomicU64,
    pub(super) stretches: AtomicU64,
    /// Draws whose twin was not made yet.
    pub(super) unmade: AtomicU64,
    /// Draws that read from a buffer we cannot name.
    pub(super) nowhere: AtomicU64,
    /// What ended the runs ([`ENDS`]).
    pub(super) ends: [AtomicU64; ENDS.len()],
    /// Draws that were held back, and how often they were let go ([`super::sorted`]).
    pub(super) held: AtomicU64,
    pub(super) let_go: AtomicU64,
}

/// What ends a run, for the log.
pub(super) const ENDS: [&str; 12] =
    ["a list's beginning", "another command", "a draw that goes by itself", "other targets", "other fixed state", "another signature", "a barrier", "a new stretch", "another pipeline", "other views or addresses for the pixel program", "other words for it", "another stencil value"];

/// The program that adds up, for all recorders.
pub(super) struct Runs {
    signature: ID3D12RootSignature,
    state: ID3D12PipelineState,
    /// How the card is told to run it: so many groups as there are runs.
    call: ID3D12CommandSignature,
    pub(super) counts: Counts,
}

// SAFETY: D3D12 objects are free-threaded.
unsafe impl Send for Runs {}
// SAFETY: as above.
unsafe impl Sync for Runs {}

impl Runs {
    pub(super) fn new(device: &ID3D12Device) -> Result<Runs, String> {
        // SAFETY: plain creations; a program of ours, with its root signature in it.
        unsafe {
            let signature: ID3D12RootSignature = device.CreateRootSignature(0, CODE).map_err(err("the root signature of the runs"))?;
            let mut desc = D3D12_COMPUTE_PIPELINE_STATE_DESC {
                pRootSignature: std::mem::ManuallyDrop::new(Some(signature.clone())),
                CS: D3D12_SHADER_BYTECODE { pShaderBytecode: CODE.as_ptr().cast(), BytecodeLength: CODE.len() },
                ..Default::default()
            };
            let made = device.CreateComputePipelineState::<ID3D12PipelineState>(&desc);
            std::mem::ManuallyDrop::drop(&mut desc.pRootSignature);
            let argument = D3D12_INDIRECT_ARGUMENT_DESC { Type: D3D12_INDIRECT_ARGUMENT_TYPE_DISPATCH, ..Default::default() };
            let desc = D3D12_COMMAND_SIGNATURE_DESC { ByteStride: 12, NumArgumentDescs: 1, pArgumentDescs: &argument, NodeMask: 0 };
            let mut call: Option<ID3D12CommandSignature> = None;
            device.CreateCommandSignature(&desc, None, &mut call).map_err(err("the call of the runs"))?;
            Ok(Runs { signature, state: made.map_err(err("the program of the runs"))?, call: call.ok_or("no call of the runs")?, counts: Counts::default() })
        }
    }

    /// Records the adding up of the stretch whose list is at byte `list` of the recorder's memory `said`, into `to`, and that the draws behind it wait for that.
    /// (All that is written there by the time the list runs counts.) The list has another compute pipeline and root signature from here on.
    ///
    /// # Safety
    /// The list is open and has our heaps; what went before is waited for; both buffers live as long as the list runs.
    pub(super) unsafe fn prepare(&self, l: &ID3D12GraphicsCommandList7, said: (&ID3D12Resource, u64), list: u64, to: u64) {
        // SAFETY: the caller's; our own root signature, with these parameters.
        unsafe {
            l.SetComputeRootSignature(&self.signature);
            l.SetPipelineState(&self.state);
            l.SetComputeRoot32BitConstant(0, list as u32, 0);
            l.SetComputeRootShaderResourceView(1, said.1);
            l.SetComputeRootUnorderedAccessView(2, to);
            l.ExecuteIndirect(&self.call, 1, said.0, list, None, 0);
            let wait = D3D12_GLOBAL_BARRIER {
                SyncBefore: D3D12_BARRIER_SYNC_COMPUTE_SHADING,
                SyncAfter: D3D12_BARRIER_SYNC(D3D12_BARRIER_SYNC_ALL_SHADING.0 | D3D12_BARRIER_SYNC_EXECUTE_INDIRECT.0),
                AccessBefore: D3D12_BARRIER_ACCESS_UNORDERED_ACCESS,
                AccessAfter: D3D12_BARRIER_ACCESS(D3D12_BARRIER_ACCESS_SHADER_RESOURCE.0 | D3D12_BARRIER_ACCESS_INDIRECT_ARGUMENT.0),
            };
            l.Barrier(&[D3D12_BARRIER_GROUP { Type: D3D12_BARRIER_TYPE_GLOBAL, NumBarriers: 1, Anonymous: D3D12_BARRIER_GROUP_0 { pGlobalBarriers: &wait } }]);
        }
    }

    pub(super) fn line(&self) -> String {
        let n = |c: &AtomicU64| c.load(Relaxed);
        let c = &self.counts;
        let ends: Vec<String> = ENDS.iter().zip(&c.ends).map(|(what, k)| format!("{what} {}", n(k))).collect();
        format!(
            "{} mesh draws in {} calls, added up in {} stretches ({} draws whose joined pipeline was not made yet, {} that read from where we cannot say; {} held back, let go {} times); runs ended by: {}",
            n(&c.draws),
            n(&c.runs),
            n(&c.stretches),
            n(&c.unmade),
            n(&c.nowhere),
            n(&c.held),
            n(&c.let_go),
            ends.join(", ")
        )
    }
}

/// Memory of the card's where a recorder's runs go: it begins anew at its end, long after the card is through with what lay there.
pub(super) struct Room {
    pub(super) buffer: ID3D12Resource,
    pub(super) va: u64,
    used: u64,
}

impl Room {
    /// (A frame has some 1,800 runs of 1.9 KB in all recorders together, and the card is three frames behind at the most.)
    /// With the pixel programs' rows a run takes 3.2 KB (12/29: 78 and 124 bytes a draw): 1,200 runs are 4 MB, but as many as before (`LARP_PC_RUNS_PIXELS=0`) 21.
    const BYTES: u64 = 32 << 20;

    pub(super) fn new(device: &ID3D12Device) -> Result<Room, String> {
        let buffer = own_buffer(device, Self::BYTES)?;
        // SAFETY: a plain query.
        let va = unsafe { buffer.GetGPUVirtualAddress() };
        Ok(Room { buffer, va, used: 0 })
    }

    fn take(&mut self, bytes: u64) -> u64 {
        if self.used + bytes > Self::BYTES {
            self.used = 0;
        }
        self.used += bytes;
        self.used - bytes
    }
}

/// The run and the stretch a recorder is at. All of it is written to memory the processor only ever writes, so what is there is kept here too.
#[derive(Default)]
pub(super) struct At {
    pub(super) room: Option<Room>,
    /// Where the processor writes the stretch's list, and how many runs it has.
    list: usize,
    runs: usize,
    head: usize,
    draws: usize,
    /// Whose run it is (an address of [`super::pipelines::Made`]).
    whose: usize,
    /// What the pixel programs' values of its draws are, where that ends it ([`pixels`]).
    of: u64,
}

/// Where the card finds a draw's number of groups.
#[derive(Clone, Copy, Debug)]
pub(super) enum Groups {
    Said(u32),
    /// In a buffer with this raw view, so many bytes on.
    At(u32, u32),
}

impl At {
    /// A stretch begins, with its list there.
    pub(super) fn begins(&mut self, list: *mut u32) {
        // SAFETY: room for it ([`LIST`]).
        unsafe { list.copy_from_nonoverlapping([0u32, 1, 1, 0].as_ptr(), 4) };
        (self.list, self.runs, self.whose) = (list as usize, 0, 0);
    }

    pub(super) fn full(&self) -> bool {
        self.runs == STRETCH
    }

    /// Whether one more draw of `whose` fits behind the last one, if nothing came between.
    pub(super) fn fits(&self, whose: usize, of: u64) -> bool {
        self.whose == whose && self.of == of && self.draws < DRAWS
    }

    /// Another run of the stretch, with its head at `(place, to)`: where it goes in the room. `row`: bytes of the mesh program's rows and of the pixel program's.
    pub(super) fn run(&mut self, (whose, of): (usize, u64), row: (u32, u32), (place, to): (u64, *mut u32)) -> u64 {
        let at = self.room.as_mut().expect("made before the stretch").take((ROWS + u64::from(row.0 + row.1) * DRAWS as u64).next_multiple_of(16));
        // SAFETY: room for them ([`HEAD`], [`LIST`]).
        unsafe {
            to.copy_from_nonoverlapping([0, row.0, at as u32, row.1].as_ptr(), 4);
            (self.list as *mut u32).add(4 + self.runs).write(place as u32);
            self.runs += 1;
            (self.list as *mut u32).write(self.runs as u32);
        }
        (self.head, self.draws, self.whose, self.of) = (to as usize, 0, whose, of);
        at
    }

    /// One more draw of the run, with its row at byte `row` of the recorder's memory.
    pub(super) fn draw(&mut self, row: u64, groups: Groups) {
        let of = match groups {
            Groups::Said(n) => [row as u32, n + 1, 0, 0],
            Groups::At(view, at) => [row as u32, 0, view, at],
        };
        // SAFETY: room for it ([`HEAD`]).
        unsafe {
            (self.head as *mut u32).add(4 + 4 * self.draws).copy_from_nonoverlapping(of.as_ptr(), 4);
            self.draws += 1;
            (self.head as *mut u32).write(self.draws as u32);
        }
    }
}

/// Raw views of the buffers addresses lie in: from and to (the card's), and the view's place. For all recorders; each keeps what it asked for.
#[derive(Default)]
pub(super) struct Windows(Mutex<Vec<[u64; 3]>>);

impl Windows {
    pub(super) fn find(&self, va: u64, make: impl FnOnce(usize) -> Option<[u64; 3]>) -> Option<[u64; 3]> {
        let mut all = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(w) = all.iter().find(|w| w[0] <= va && va < w[1]) {
            return Some(*w);
        }
        let made = make(all.len())?;
        all.push(made);
        Some(made)
    }
}

/// A twin and how its rows are filled.
pub(super) type Twin = (Arc<super::pipelines::Made>, Rows);

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    type Forms = [(u64, Vec<u8>, Vec<[u32; 3]>, u32)];

    /// A file with forms: hash, code, layout, bytes of a row; what pixel programs read of their tables; and forms of pixel programs, for which the mesh programs hand on
    /// the draw's number.
    pub(in crate::render) fn file(name: &str, forms: &Forms, reads: &[(u64, &[u32])], pixels: &Forms) -> File {
        let path = std::env::temp_dir().join("hustler_pc_render_test").join(format!("{name}-{}.runs", std::process::id()));
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, written(forms, !pixels.is_empty())).unwrap();
        if !pixels.is_empty() {
            std::fs::write(path.with_extension("pixels"), written(pixels, false)).unwrap();
        }
        let mut all = b"READS1\0\0".to_vec();
        all.extend([reads.len() as u32, 0].iter().flat_map(|w| w.to_le_bytes()));
        for (hash, entries) in reads {
            all.extend(hash.to_le_bytes());
            all.extend([entries.len() as u32, 0].iter().chain(*entries).flat_map(|w| w.to_le_bytes()));
        }
        std::fs::write(path.with_extension("reads"), all).unwrap();
        File::open(&path).unwrap()
    }

    fn written(forms: &Forms, hands: bool) -> Vec<u8> {
        let (mut head, mut body) = (b"RUNS1\0\0\0".to_vec(), Vec::new());
        head.extend([forms.len() as u32, 0].iter().flat_map(|w| w.to_le_bytes()));
        let from = head.len() + 32 * forms.len();
        for (hash, code, layout, row) in forms {
            head.extend(hash.to_le_bytes());
            head.extend(((from + body.len()) as u64).to_le_bytes());
            head.extend([code.len() as u32, layout.len() as u32, *row, hands.into()].iter().flat_map(|w| w.to_le_bytes()));
            body.extend(code);
            body.extend(layout.iter().flatten().flat_map(|w| w.to_le_bytes()));
        }
        head.extend(body);
        head
    }
}
