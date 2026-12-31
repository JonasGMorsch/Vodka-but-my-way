//! The screen: what the engine shows goes into the buffer its window shows next (`docs/PC_RENDER.md`, "Present").
//!
//! The engine presents its picture and, in most modes, a second one over it: the interface, in a size of its own, its colours multiplied by how
//! much they cover. The console's display lays one over the other. Here a draw does, straight into the swap chain's buffer, when the engine's
//! thread that feeds the queues comes to the present: what drew the pictures is on its way by then, on the same queue, and it is certain which
//! buffer is next.
//!
//! Over both lie the panels of ours that are open ([`crate::panels`]): the draw reads their texels from ordinary memory, as they were painted.
//!
//! With frame generation ([`super::between`]) there is a picture between two of the engine's: made here, from the picture without what lies over it,
//! which both get then; [`paced`] shows them. `LARP_FG_BESIDE=1`: AMD's library makes it on a queue of its own ([`Beside`]), while the
//! engine's queue goes on with the next frame.
//!
//! The window is the engine's own ([`crate::system`] makes it); [`frames`] counts what it shows, and [`pictures`] of it are for whoever asks.
use std::collections::BTreeMap;
use std::mem::ManuallyDrop;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Instant;

use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Direct3D::D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST;
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::core::{BOOL, Interface};

use super::slow::{self, On};
use super::submit::lock;
use super::fidelityfx::{Between, Generator, Library};
use super::textures::{Tex, Textures};
use super::xess::{self, Intel};
use super::{anti_lag, between, frames, late, pictures};
use crate::d3d::err;
use crate::panels::Pane;
use crate::system::{self, window};
use crate::title::get;

#[path = "screen_layer.rs"]
mod layer;
#[path = "screen_paced.rs"]
mod paced;
#[path = "screen_steps.rs"]
mod steps;
pub(crate) use paced::rate;

/// Buffers of the window: one is on the screen, one waits for it, one is drawn into.
const BUFFERS: u32 = 3;
/// Presents the card may not be through with. The next one waits.
const IN_THE_AIR: usize = 8;
/// Pictures drawn by all their lists: two by each of the engine's queue, one by each of [`Beside::over`].
const PICTURES: u32 = 3 * IN_THE_AIR as u32;
/// `LARP_FG_PATCHES=1` (live): where the two pictures for Intel's library differ in our panels alone, one is drawn whole. (Off: no gain at 3840x2160, session q55.)
static PATCHES: super::live::Live = super::live::Live::new("LARP_FG_PATCHES");
/// The player wants the picture without the engine's warm tint (`colour_filter`).
static FILTER: AtomicBool = AtomicBool::new(false);

/// Whether the picture's warm tint is taken out, from the next frame on. The interface over it stays as it is.
pub(crate) fn filter(on: bool) {
    if FILTER.swap(on, Relaxed) != on {
        tracing::info!("screen: the picture's warm tint is {}", if on { "taken out" } else { "left in" });
    }
}

const CORNER: &[u8] = include_bytes!("../../shaders/screen_corner.dxil");
const TEXEL: &[u8] = include_bytes!("../../shaders/screen_texel.dxil");
const PANE: &[u8] = include_bytes!("../../shaders/screen_pane.dxil");

/// One of the pictures of a present, as the engine describes it. (Each covers the whole screen: it asks for nothing else.)
#[repr(C)]
pub(crate) struct Plane {
    token: u64,
    count: u32,
    resources: *const usize,
    part: [usize; 2],
    colours: u32,
    rest: [u32; 7],
}
const _: () = assert!(size_of::<Plane>() == 72);
/// The colours of a picture for a screen in HDR (`DXGI_COLOR_SPACE_RGB_FULL_G2084_NONE_P2020`).
const BRIGHT: u32 = 12;

/// Somebody who wants to have what the window shows.
pub(crate) trait Shots: Send {
    fn wants(&self, frame: u64) -> bool;
    fn take(&self, frame: u64, shot: Shot);
}

/// What the window showed.
pub(crate) struct Shot {
    pub(crate) size: [u32; 2],
    pub(crate) format: DXGI_FORMAT,
    /// From one row to the next.
    pub(crate) pitch: usize,
    pub(crate) rows: Vec<u8>,
    /// As [`Laid::white`].
    pub(crate) white: f32,
}

pub(crate) struct Screen(Mutex<State>);

struct State {
    device: ID3D12Device,
    /// The engine's graphics queue; and the one the frame at hand is shown behind.
    main: ID3D12CommandQueue,
    queue: ID3D12CommandQueue,
    textures: Arc<Textures>,
    shots: Box<dyn Shots>,
    /// The window for pictures of a size, once there is one.
    window: fn([u32; 2]) -> Option<usize>,
    /// What of ours lies over a picture of a size.
    over: fn([u32; 2]) -> Vec<Arc<Pane>>,
    /// Whether the picture's warm tint is taken out ([`filter`]).
    filtered: fn() -> bool,
    sheets: Vec<Sheet>,
    pass: Pass,
    air: Air,
    chain: Option<Chain>,
    /// In the place of the chain while the player wants generated pictures.
    evenly: Option<Evenly>,
    /// When the tick of the last picture began ([`late`]).
    input: Option<Instant>,
    /// Why there are none although the player wants them: nobody tries again until they were off.
    refused: bool,
    generated: u64,
    /// The window is gone, and the run ends.
    lost: bool,
    shown: u64,
    covered: u64,
    microseconds: u64,
    whys: BTreeMap<String, u64>,
}

impl Screen {
    /// `queue`: the one the engine's graphics lists run on.
    pub(crate) fn new(
        device: &ID3D12Device,
        queue: ID3D12CommandQueue,
        textures: Arc<Textures>,
        shots: Box<dyn Shots>,
        window: fn([u32; 2]) -> Option<usize>,
        over: fn([u32; 2]) -> Vec<Arc<Pane>>,
    ) -> Result<Screen, String> {
        Ok(Screen(Mutex::new(State {
            device: device.clone(),
            main: queue.clone(),
            queue,
            textures,
            shots,
            window,
            over,
            filtered: || FILTER.load(Relaxed),
            sheets: Vec::new(),
            pass: Pass::new(device)?,
            air: Air::new(device, D3D12_COMMAND_LIST_TYPE_DIRECT)?,
            chain: None,
            evenly: None,
            input: None,
            refused: false,
            generated: 0,
            lost: false,
            shown: 0,
            covered: 0,
            microseconds: 0,
            whys: BTreeMap::new(),
        })))
    }

    /// The engine shows a frame of `count` pictures.
    ///
    /// # Safety
    /// So many of them are at `first`, as the engine describes them. What draws them was given to the queue.
    pub(crate) unsafe fn show(&self, count: u32, first: *const Plane) {
        // SAFETY: the caller's.
        unsafe { self.show_on(count, first, None) }
    }

    /// The same for a frame whose end is not on the engine's graphics queue but on this one, and what has the first wait for it.
    ///
    /// # Safety
    /// As for [`Self::show`].
    pub(crate) unsafe fn show_on(&self, count: u32, first: *const Plane, end: Option<(ID3D12CommandQueue, &dyn Fn())>) {
        let mut s = lock(&self.0);
        if s.lost || count == 0 || first.is_null() {
            return;
        }
        let began = Instant::now();
        // SAFETY: the caller's.
        let done = s.show(unsafe { std::slice::from_raw_parts(first, count as usize) }, end);
        s.microseconds += began.elapsed().as_micros() as u64;
        slow::spent(On::Screen, began.elapsed());
        slow::span(began, "hands over the picture", String::new);
        if let Err(why) = done {
            // (A device that is gone does not come back.)
            // SAFETY: a plain query.
            if unsafe { s.device.GetDeviceRemovedReason() }.is_err() {
                system::lost(&format!("a present: {why}{}", super::crash::told(&s.device)));
            }
            note(&mut s.whys, why);
        }
    }

    pub(crate) fn line(&self) -> String {
        let s = lock(&self.0);
        let evenly = s.evenly.as_ref().map(|e| format!("{}x{} of format {}, with frame generation", e.size[0], e.size[1], e.format.0));
        let chain = s.chain.as_ref().map_or(evenly.unwrap_or("no window yet".into()), |c| {
            let white = if c.white > 0.0 { format!(", in HDR with white at {} nits", c.white) } else { String::new() };
            format!("{}x{} of format {}{}{white}", c.size[0], c.size[1], c.format.0, if c.tears { ", not held by the screen's refresh" } else { "" })
        });
        let generated = if s.generated > 0 { format!(", {} generated between them", s.generated) } else { String::new() };
        let layer = s.evenly.as_ref().and_then(|e| e.layer.as_ref());
        let layer = layer.map_or(String::new(), |l| format!(", {} laid behind the engine's queue ({} not, with a texture of the frame before)", l.made, l.left));
        format!(
            "screen: {} frames shown{generated}{layer}, {} with something laid over the picture ({chain}); {:.1} ms in that; {} lists; not shown: {:?}",
            s.shown,
            s.covered,
            s.microseconds as f64 / 1000.0,
            s.air.all.len(),
            s.whys
        )
    }
}

/// Something was not shown. The log has it once.
fn note(whys: &mut BTreeMap<String, u64>, why: String) {
    if !whys.contains_key(&why) {
        tracing::warn!("PC renderer: not shown: {why}");
    }
    *whys.entry(why).or_default() += 1;
}

/// The formats a window shows, without what they say of how colours are kept: what the display is given is what lies in the texture.
fn shown_as(format: u32) -> Option<DXGI_FORMAT> {
    Some(match format {
        27..=29 => DXGI_FORMAT_R8G8B8A8_UNORM,
        87 | 90 | 91 => DXGI_FORMAT_B8G8R8A8_UNORM,
        23 | 24 => DXGI_FORMAT_R10G10B10A2_UNORM,
        9 | 10 => DXGI_FORMAT_R16G16B16A16_FLOAT,
        _ => return None,
    })
}

impl State {
    /// Until the card is through with every list of ours.
    fn settle(&mut self) -> Result<(), String> {
        if let Some(layer) = self.evenly.as_mut().and_then(|e| e.layer.as_mut()) {
            layer.settle()?;
        }
        settle(&mut self.air, &self.queue, self.evenly.as_mut().and_then(|e| e.beside.as_mut()))
    }

    fn show(&mut self, planes: &[Plane], end: Option<(ID3D12CommandQueue, &dyn Fn())>) -> Result<(), String> {
        self.queue = self.main.clone();
        // (`n` is the last picture's number: this one is the next.)
        let asks = Instant::now();
        if let Some(n) = in_step().and_then(|ahead| (self.air.n + 1).checked_sub(ahead)) {
            self.air.wait(n)?;
        }
        let came = Instant::now();
        late::waited(came - asks);
        // (Without frame generation the last picture went to the window by itself, when the card had made it.)
        late::seen(self.input.take());
        self.input = late::shows();
        let frame = frames::so_far() + 1;
        // The picture is the one for a bright screen, if there is one (it comes second then); else the first.
        let under = planes.iter().position(|p| p.colours == BRIGHT).unwrap_or(0);
        let texture = |p: &Plane| -> Result<(Arc<Tex>, DXGI_FORMAT), String> {
            if p.count == 0 || p.resources.is_null() {
                return Err("a present without a picture".into());
            }
            // SAFETY: the engine's array of as many resources.
            let object = unsafe { get::<usize>(p.resources as usize) };
            let tex = self.textures.get(object).ok_or("nothing was drawn into its picture")?;
            let format = shown_as(tex.format).ok_or_else(|| format!("no window shows format {}", tex.format))?;
            Ok((tex, format))
        };
        let (picture, format) = texture(&planes[under])?;
        // (More than one over the picture never comes.)
        let over = planes.iter().enumerate().find(|&(i, _)| i != under).map(|(_, p)| texture(p).map(|(t, f)| (t, f, p.colours == BRIGHT))).transpose()?;
        let size = [picture.title.width as u32, picture.title.height];
        let maker = between::maker();
        self.refused &= maker.is_some();
        // (Pictures for a bright screen have other numbers than the generation is told of.)
        let maker = maker.filter(|_| !self.refused && planes[under].colours != BRIGHT);
        let inputs = maker.and_then(|_| between::taken());
        // (Intel's buffers are made for frames of a kind: until there is one that says which, the window has those of before, or for the frames the
        // engine's upscaler was made for. Making them takes a third of a second, which stood in the world's first frame.)
        let kind = match maker {
            Some(between::Maker::Intel) => inputs.as_ref().map(xess::kind).or_else(|| self.evenly.as_ref().and_then(|e| e.kind)).or_else(|| between::to_come().map(xess::kind_of)),
            _ => None,
        };
        let evenly = maker == Some(between::Maker::Amd) || kind.is_some();
        between::shows(maker.filter(|_| evenly));
        // (A window without generated pictures shows what the engine's own queue made.)
        match end {
            Some((queue, _)) if evenly => self.queue = queue,
            Some((_, join)) => join(),
            None => {}
        }
        let window = match (&self.chain, &self.evenly) {
            (Some(chain), _) if !evenly => chain.window,
            (_, Some(e)) if evenly && e.kind == kind => e.window,
            (chain, e) => {
                let has = chain.as_ref().map(|c| c.window).or(e.as_ref().map(|e| e.window));
                let window = has.or_else(|| (self.window)(size)).ok_or("there is no window")?;
                if has.is_some() {
                    // (A window has buffers of one kind: those of before go first.)
                    self.settle()?;
                    (self.chain, self.evenly) = (None, None);
                }
                if evenly {
                    self.evenly = match Evenly::new(&self.device, self.air.fence.clone(), window, size, format, kind, kind.is_none() && beside()) {
                        Ok(evenly) => Some(evenly),
                        Err(why) => {
                            self.refused = true;
                            return Err(format!("frame generation: {why}"));
                        }
                    };
                } else {
                    self.chain = Some(Chain::new(&self.device, &self.queue, window, size, format, None)?);
                }
                window
            }
        };
        if !window::lives(window) {
            self.lost = true;
            system::end("its window is gone");
            return Ok(());
        }
        if evenly {
            return self.show_evenly(came, frame, (size, format), picture, over, inputs);
        }
        let chain = self.chain.as_mut().ok_or("there is no window")?;
        if (chain.size, chain.format) != (size, format) {
            self.air.settle(&self.queue)?;
            chain.change(&self.device, size, format)?;
        }
        let n = self.air.open(&self.device)?;
        let flight = &mut self.air.all[n];
        let list = flight.list.clone();
        // SAFETY: a plain query.
        let turn = unsafe { chain.swap.GetCurrentBackBufferIndex() } as usize;
        let (buffer, view) = &chain.targets[turn];
        let panes = (self.over)(size);
        // SAFETY: an open list of ours; the buffer, the pictures (kept with the list) and the panels' sheets live until it has run.
        let read = unsafe {
            barrier(&list, buffer, Use::Shown, Use::Target);
            let laid = Laid {
                under: Part { texture: &picture.resource, format, bright: planes[under].colours == BRIGHT },
                over: over.as_ref().map(|(t, f, bright)| Part { texture: &t.resource, format: *f, bright: *bright }),
                white: chain.white,
                filtered: (self.filtered)(),
            };
            self.pass.draw(&self.device, &list, n as u32, *view, size, format, &laid)?;
            for pane in &panes {
                let sheet = Sheet::of(&mut self.sheets, &self.device, pane, self.air.fence.GetCompletedValue());
                let laid = sheet.and_then(|at| self.pass.lay(&self.device, &list, format, pane, at, chain.white));
                // (The picture is shown without it, then.)
                if let Err(why) = laid {
                    note(&mut self.whys, format!("a panel: {why}"));
                }
            }
            let mut now = Use::Target;
            let read = if self.shots.wants(frame) {
                barrier(&list, buffer, now, Use::CopiedFrom);
                now = Use::CopiedFrom;
                Some(read_back(&self.device, &list, buffer)?)
            } else {
                None
            };
            barrier(&list, buffer, now, Use::Shown);
            read
        };
        flight.pictures.push(picture);
        self.covered += u64::from(over.is_some());
        flight.pictures.extend(over.map(|(t, ..)| t));
        self.air.fly(n, &self.queue)?;
        self.sheets.iter_mut().filter(|s| s.until == u64::MAX).for_each(|s| s.until = self.air.n);
        if let Some((bytes, footprint)) = read {
            self.air.settle(&self.queue)?;
            let shot = Shot { size, format, pitch: footprint.RowPitch as usize, rows: mapped(&bytes)?, white: chain.white };
            self.shots.take(frame, shot);
        }
        between::goes(false);
        let sent = Instant::now();
        chain.present()?;
        Shown::tell(&self.air, [came, sent, Instant::now()]);
        self.shown += 1;
        frames::shown();
        Ok(())
    }

    /// [`Self::show`] with frame generation: the engine's picture and the one between it and the last are drawn as the window is to have them, and
    /// join the line of those to be shown.
    fn show_evenly(
        &mut self,
        came: Instant,
        frame: u64,
        (size, format): ([u32; 2], DXGI_FORMAT),
        picture: Arc<Tex>,
        over: Option<(Arc<Tex>, DXGI_FORMAT, bool)>,
        inputs: Option<between::Inputs>,
    ) -> Result<(), String> {
        let e = self.evenly.as_mut().ok_or("there is no window")?;
        if (e.size, e.format) != (size, format) {
            if let Some(layer) = &mut e.layer {
                layer.settle()?;
            }
            settle(&mut self.air, &self.queue, e.beside.as_mut())?;
            e.change(size, format)?;
        }
        let (step, follows) = e.beat.step(came, std::mem::take(&mut e.waited));
        let set = e.set(&self.device)?;
        // (Intel's library gets the engine's picture twice, without and with what lies over it, and makes the one between by itself.)
        let intels = e.kind.is_some();
        if let Some(inputs) = inputs.as_ref().filter(|_| !intels) {
            // (What the card has of the one before is waited for: it goes.)
            if e.made.as_ref().is_some_and(|made| made.of != Made::kind(inputs)) {
                settle(&mut self.air, &self.queue, e.beside.as_mut())?;
            }
            if let Err(why) = e.prepare(&self.device, inputs) {
                self.refused = true;
                return Err(why);
            }
        }
        let n = self.air.open(&self.device)?;
        let flight = &mut self.air.all[n];
        let list = flight.list.clone();
        let panes = (self.over)(size);
        // SAFETY: an open list of ours; the pictures and the panels' sheets are kept until it has run, what is ours goes only behind that.
        let shot = self.shots.wants(frame);
        // (Two of the engine's textures that are read behind its queue's list: see there.)
        let layered = e.layer.as_mut().is_some_and(|l| l.may(&picture, over.as_ref().map(|(t, ..)| t))) && !shot;
        // (The engine has its interface in the picture as a rule. Then the picture with our panels differs from the one without in their places alone, and only those are
        // drawn: on an RX 6800 at 3840x2160 a whole picture is a quarter of a millisecond of every frame.)
        let patches = (intels && over.is_none() && inputs.is_some() && !shot && !layered && PATCHES.get().is_some_and(|n| n != 0)).then(|| panes.iter().filter_map(|p| patch(p, size)).collect::<Vec<_>>());
        // (What a shot is read back from is made in one list.)
        let apart = e.beside.is_some() && !shot;
        let (mut both, later, read) = unsafe {
            let mut read = Vec::new();
            // (The frame before is there until the next line.)
            let before = e.made.as_ref().filter(|_| shot && between::shots());
            if let Some(Made { world, .. }) = before {
                barrier(&list, world, Use::Home, Use::CopiedFrom);
                read.push(read_back(&self.device, &list, world)?);
                barrier(&list, world, Use::CopiedFrom, Use::Home);
            }
            let (both, later) = match &inputs {
                _ if intels => (false, None),
                Some(inputs) => e.generate(&list, &picture.resource, inputs, follows, apart).unwrap_or_else(|why| {
                    self.refused = true;
                    note(&mut self.whys, format!("frame generation: {why}"));
                    (false, None)
                }),
                None => {
                    e.fresh = true;
                    (false, None)
                }
            };
            if !both {
                read.clear();
            }
            // (The generated one is drawn behind its generation then.)
            for (i, Drawn { texture: target, view, .. }) in set.iter().enumerate().skip(usize::from(later.is_some())) {
                if layered {
                    break;
                }
                let bare = i == 0 && intels;
                let under = match &e.made {
                    _ if i == 1 || bare && inputs.is_some() => &picture.resource,
                    Some(made) if both => &made.output,
                    _ => continue,
                };
                barrier(&list, target, Use::Home, Use::Target);
                let laid = Laid {
                    under: Part { texture: under, format, bright: false },
                    over: over.as_ref().filter(|_| !bare).map(|(t, f, bright)| Part { texture: &t.resource, format: *f, bright: *bright }),
                    white: 0.0,
                    filtered: (self.filtered)(),
                };
                let rooms = match &patches {
                    Some(patches) if i == 1 => &patches[..],
                    _ => &[whole(size)],
                };
                for room in rooms {
                    self.pass.draw_in(&self.device, &list, (n + i * IN_THE_AIR) as u32, *view, (size, *room), format, &laid)?;
                }
                for pane in panes.iter().filter(|_| !bare) {
                    let sheet = Sheet::of(&mut self.sheets, &self.device, pane, self.air.fence.GetCompletedValue());
                    let laid = sheet.and_then(|at| self.pass.lay(&self.device, &list, format, pane, at, 0.0));
                    if let Err(why) = laid {
                        note(&mut self.whys, format!("a panel: {why}"));
                    }
                }
                let mut now = Use::Target;
                if shot && (i == 1 || !read.is_empty()) {
                    barrier(&list, target, now, Use::CopiedFrom);
                    now = Use::CopiedFrom;
                    read.push(read_back(&self.device, &list, target)?);
                }
                barrier(&list, target, now, Use::Home);
            }
            (both, later, read)
        };
        // (By the time the other queue draws it the engine may be at the next interface.)
        let mut kept = None;
        if let (Some(_), true, Some((t, f, bright)), Some(made)) = (later, both, &over, &mut e.made) {
            // SAFETY: an open list; the engine's texture is kept with it, ours until its other reader is through.
            let copy = unsafe { made.interface(&self.device, &list, &t.resource) };
            kept = Some((copy?, *f, *bright));
        }
        flight.pictures.push(picture.clone());
        self.covered += u64::from(over.is_some());
        flight.pictures.extend(over.as_ref().map(|(t, ..)| t.clone()));
        flight.inputs = inputs.clone();
        if let Some(layer) = &e.layer {
            // (The engine may draw into the textures of the last frame from here on.)
            layer.air.before(&self.queue)?;
        }
        if let Some(beside) = &e.beside {
            // (The textures of the last picture between are written again. As a rule it is long made.)
            beside.over.before(&self.queue)?;
        }
        self.air.fly(n, &self.queue)?;
        let mut made = self.air.n;
        if let Some(layer) = &mut e.layer {
            let mut laid = Vec::new();
            // SAFETY: a plain query.
            let done = unsafe { self.air.fence.GetCompletedValue() };
            for pane in panes.iter().filter(|_| layered) {
                match Sheet::of(&mut self.sheets, &self.device, pane, done) {
                    Ok(at) => laid.push((pane.clone(), at)),
                    Err(why) => note(&mut self.whys, format!("a panel: {why}")),
                }
            }
            let wants = layered.then(|| layer::Wants { under: (&picture, format), over: over.as_ref().map(|(t, f, _)| (t, *f)), filtered: (self.filtered)(), panes: &laid });
            layer.make(&self.device, &self.air, &set, size, format, wants.as_ref())?;
            // (The thread that shows waits for this one's fence.)
            made = layer.air.n;
        }
        if let Some(beside) = &mut e.beside {
            if let (Some(frame), Some(ours)) = (later, &mut e.made)
                && let Err(why) = beside.generate(&self.device, &self.air, ours, size, &inputs, !both, frame)
            {
                self.refused = true;
                both = false;
                note(&mut self.whys, format!("frame generation: {why}"));
            }
            let m = beside.over.open(&self.device)?;
            let list = beside.over.all[m].list.clone();
            if let (Some(_), true, Some(ours)) = (later, both, &e.made) {
                let Drawn { texture: target, view, .. } = &set[0];
                let laid = Laid {
                    under: Part { texture: &ours.output, format, bright: false },
                    over: kept.as_ref().map(|(t, f, bright)| Part { texture: t, format: *f, bright: *bright }),
                    white: 0.0,
                    filtered: (self.filtered)(),
                };
                // SAFETY: an open list; the set is the frame's until it is shown, the rest is kept until the engine's queue has waited for this list.
                unsafe {
                    barrier(&list, target, Use::Home, Use::Target);
                    self.pass.draw(&self.device, &list, (m + 2 * IN_THE_AIR) as u32, *view, size, format, &laid)?;
                    for pane in &panes {
                        let sheet = Sheet::of(&mut self.sheets, &self.device, pane, self.air.fence.GetCompletedValue());
                        let laid = sheet.and_then(|at| self.pass.lay(&self.device, &list, format, pane, at, 0.0));
                        if let Err(why) = laid {
                            note(&mut self.whys, format!("a panel: {why}"));
                        }
                    }
                    barrier(&list, target, Use::Target, Use::Home);
                }
            }
            beside.over.all[m].kept.extend(kept.map(|(t, ..)| t));
            // (The thread that shows waits for this one's fence, with a picture between or without.)
            self.air.before(&beside.after)?;
            beside.work.before(&beside.after)?;
            beside.over.fly(m, &beside.after)?;
            made = beside.over.n;
        }
        // (A sheet the other queue reads is free once the engine's has waited for that: with its next list.)
        let until = self.air.n + u64::from(e.beside.is_some() || e.layer.is_some());
        self.sheets.iter_mut().filter(|s| s.until == u64::MAX).for_each(|s| s.until = until);
        if let Some((_, footprint)) = read.first() {
            self.air.settle(&self.queue)?;
            let (pitch, height) = (footprint.RowPitch as usize, size[1] * read.len() as u32);
            let mut rows = Vec::new();
            for (n, (bytes, _)) in read.iter().enumerate() {
                rows.extend(mapped(bytes)?);
                // (The last row of each ends with its last texel.)
                rows.resize((n + 1) * pitch * size[1] as usize, 0);
            }
            self.shots.take(frame, Shot { size: [size[0], height], format, pitch, rows, white: 0.0 });
        }
        anti_lag::ends();
        between::goes(both || intels && inputs.is_some());
        let sent = Instant::now();
        let told = e.paced.give(paced::Frame { set, patches, both, made, step, inputs: inputs.filter(|_| intels), input: self.input.take() }).map(|waited| {
            late::waited(waited);
            e.waited = waited;
        });
        // (Intel's window shows nothing any more when that went wrong.)
        self.refused |= intels && told.is_err();
        Shown::tell(&self.air, [came, sent, Instant::now()]);
        self.shown += 1;
        self.generated += u64::from(both) + e.paced.generated();
        frames::shown();
        told
    }
}

impl Drop for State {
    fn drop(&mut self) {
        // (Nothing goes while the card has it. Of a device that is gone nobody has anything.)
        let _ = self.settle();
    }
}

fn settle(air: &mut Air, queue: &ID3D12CommandQueue, beside: Option<&mut Beside>) -> Result<(), String> {
    air.settle(queue)?;
    if let Some(b) = beside {
        b.work.settle(&b.compute)?;
        b.over.settle(&b.after)?;
    }
    Ok(())
}

/// `LARP_FG_BESIDE=1`: AMD's library makes its pictures beside the engine's next frame ([`Beside`]). On a RX 7900 XT at 1440p that is 0.2 ms a frame
/// (1.1 for the generation, not 1.3), too little for two more queues on everybody's card.
fn beside() -> bool {
    on("LARP_FG_BESIDE")
}

/// The queues for a picture between two that is made while the engine's queue is at the next frame. (After RYUKI 3.0's `LARP_FG_ASYNC`,
/// GPL-3.0-or-later.)
///
/// On the engine's queue every frame waited for the generation of the picture before it. Here that queue only copies what the generation reads and
/// prepares it; the picture is made on a queue for compute, and what lies over it is drawn on a third, which signals for every frame when its
/// pictures can be shown.
struct Beside {
    compute: ID3D12CommandQueue,
    work: Air,
    after: ID3D12CommandQueue,
    over: Air,
}

impl Beside {
    fn new(device: &ID3D12Device) -> Result<Beside, String> {
        let queue = |kind, rank: D3D12_COMMAND_QUEUE_PRIORITY| {
            let desc = D3D12_COMMAND_QUEUE_DESC { Type: kind, Priority: rank.0, ..Default::default() };
            // SAFETY: a plain creation.
            unsafe { device.CreateCommandQueue::<ID3D12CommandQueue>(&desc) }.map_err(err("a queue for frame generation"))
        };
        let (made, drawn) = (D3D12_COMMAND_LIST_TYPE_COMPUTE, D3D12_COMMAND_LIST_TYPE_DIRECT);
        Ok(Beside {
            compute: queue(made, D3D12_COMMAND_QUEUE_PRIORITY_NORMAL)?,
            work: Air::new(device, made)?,
            after: queue(drawn, D3D12_COMMAND_QUEUE_PRIORITY_HIGH)?,
            over: Air::new(device, drawn)?,
        })
    }

    /// Makes the picture between of the frame that `engines` list was sent for last.
    #[allow(clippy::too_many_arguments)]
    fn generate(
        &mut self,
        device: &ID3D12Device,
        engines: &Air,
        made: &mut Made,
        size: [u32; 2],
        inputs: &Option<between::Inputs>,
        reset: bool,
        frame: u64,
    ) -> Result<(), String> {
        let n = self.work.open(device)?;
        let flight = &mut self.work.all[n];
        flight.inputs = inputs.clone();
        let list = flight.list.clone();
        // SAFETY: an open list for compute, sent behind the preparation; the engine's queue waits for it before it writes the textures again.
        let told = unsafe { made.generator.generate(&list, size, [&made.world, &made.output], reset, frame) };
        engines.before(&self.compute)?;
        self.work.fly(n, &self.compute)?;
        told
    }
}

/// The window while there are generated pictures.
struct Evenly {
    paced: paced::Paced,
    /// None: AMD's pictures are made on the engine's queue.
    beside: Option<Beside>,
    /// What Intel's library is given is made behind the engine's queue.
    layer: Option<layer::Layer>,
    /// Intel's library makes them, for frames of this kind ([`xess::kind`]).
    kind: Option<u32>,
    window: usize,
    size: [u32; 2],
    format: DXGI_FORMAT,
    beat: paced::Beat,
    /// For how long the last present did so.
    waited: std::time::Duration,
    /// One that nobody else has is free: the card has copied it.
    sets: Vec<Arc<paced::Set>>,
    made: Option<Made>,
    /// What the generation remembers is not the frame before the next.
    fresh: bool,
}

/// AMD's frame generation, and what it reads and writes besides the frame's depth and motion.
struct Made {
    generator: Generator,
    of: ([u32; 2], u32),
    /// The engine's picture, in the format the window has.
    world: ID3D12Resource,
    output: ID3D12Resource,
    /// The interface, for the queue behind the generation.
    interface: Option<ID3D12Resource>,
}

impl Made {
    /// What one has to be made for.
    fn kind(inputs: &between::Inputs) -> ([u32; 2], u32) {
        (inputs.largest, inputs.flags)
    }

    /// Records a copy of the engine's interface, which is at home: the copy is as well then.
    ///
    /// # Safety
    /// An open list; the engine's texture lives until it has run, and who reads the copy keeps it.
    unsafe fn interface(&mut self, device: &ID3D12Device, list: &ID3D12GraphicsCommandList7, of: &ID3D12Resource) -> Result<ID3D12Resource, String> {
        // SAFETY: plain queries.
        let like = |t: &ID3D12Resource| unsafe { t.GetDesc() };
        let same = |t: &&ID3D12Resource| {
            let (a, b) = (like(t), like(of));
            (a.Width, a.Height, a.DepthOrArraySize, a.MipLevels, a.Format) == (b.Width, b.Height, b.DepthOrArraySize, b.MipLevels, b.Format)
        };
        let copy = match self.interface.as_ref().filter(same) {
            Some(copy) => copy.clone(),
            None => self.interface.insert(texture_like(device, of)?).clone(),
        };
        // SAFETY: the caller's.
        unsafe {
            barrier(list, &copy, Use::Home, Use::CopiedInto);
            list.CopyResource(&copy, of);
            barrier(list, &copy, Use::CopiedInto, Use::Home);
        }
        Ok(copy)
    }
}

/// A picture of ours that is drawn, at home before and after.
struct Drawn {
    texture: ID3D12Resource,
    view: D3D12_CPU_DESCRIPTOR_HANDLE,
    _heap: ID3D12DescriptorHeap,
}

// SAFETY: D3D12 resources are free-threaded, and the view is only a number.
unsafe impl Send for Drawn {}
// SAFETY: as above.
unsafe impl Sync for Drawn {}

impl Drawn {
    fn new(device: &ID3D12Device, size: [u32; 2], format: DXGI_FORMAT) -> Result<Drawn, String> {
        // (Written by a program too, if one lays the interface over it.)
        let written = if layer::wanted_ever() && layer::Layer::writes(device, format) { D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS } else { D3D12_RESOURCE_FLAG_NONE };
        let texture = texture_of_ours(device, size, format, D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET | written)?;
        let desc = D3D12_DESCRIPTOR_HEAP_DESC { Type: D3D12_DESCRIPTOR_HEAP_TYPE_RTV, NumDescriptors: 1, ..Default::default() };
        // SAFETY: plain creations, one view in a heap for one.
        unsafe {
            let heap: ID3D12DescriptorHeap = device.CreateDescriptorHeap(&desc).map_err(err("the view of a picture to show"))?;
            let view = heap.GetCPUDescriptorHandleForHeapStart();
            device.CreateRenderTargetView(&texture, None, view);
            Ok(Drawn { texture, view, _heap: heap })
        }
    }
}

impl Evenly {
    /// `made`: the fence of the engine's side. `beside`: AMD's pictures are made on a queue of their own ([`Beside`]).
    #[allow(clippy::too_many_arguments)]
    fn new(
        device: &ID3D12Device,
        made: ID3D12Fence,
        window: usize,
        size: [u32; 2],
        format: DXGI_FORMAT,
        kind: Option<u32>,
        beside: bool,
    ) -> Result<Evenly, String> {
        let beside = beside.then(|| Beside::new(device)).transpose()?;
        let layer = (kind.is_some() && layer::wanted_ever() && layer::Layer::writes(device, format)).then(|| layer::Layer::new(device)).transpose()?;
        if layer.is_some() {
            tracing::info!("frame generation: the interface can be laid over the picture beside the engine's next frame (LARP_FG_LAYER)");
        }
        let made = layer.as_ref().map(|l| l.air.fence.clone()).or(beside.as_ref().map(|b| b.over.fence.clone())).unwrap_or(made);
        let paced = paced::Paced::new(device, made, window, size, format, kind)?;
        Ok(Evenly { paced, beside, layer, kind, window, size, format, beat: Default::default(), waited: Default::default(), sets: Vec::new(), made: None, fresh: true })
    }

    /// (The card is through with every present.)
    fn change(&mut self, size: [u32; 2], format: DXGI_FORMAT) -> Result<(), String> {
        self.paced.change(size, format)?;
        self.sets.clear();
        (self.size, self.format, self.made, self.fresh) = (size, format, None, true);
        Ok(())
    }

    fn set(&mut self, device: &ID3D12Device) -> Result<Arc<paced::Set>, String> {
        // (One is in the thread's hand, some wait: there are never many.)
        if let Some(free) = self.sets.iter().find(|set| Arc::strong_count(set) == 1) {
            return Ok(free.clone());
        }
        let one = || Drawn::new(device, self.size, self.format);
        let made = Arc::new([one()?, one()?]);
        self.sets.push(made.clone());
        Ok(made)
    }

    /// The generation for frames like this one is there afterwards. (The card is through with one for others.)
    fn prepare(&mut self, device: &ID3D12Device, inputs: &between::Inputs) -> Result<(), String> {
        let of = Made::kind(inputs);
        if self.made.as_ref().is_some_and(|made| made.of == of) {
            return Ok(());
        }
        self.ready(device, super::hooks::upscaler::generates().ok_or("nobody makes generated pictures")?, inputs)
    }

    fn ready(&mut self, device: &ID3D12Device, library: &'static Library, inputs: &between::Inputs) -> Result<(), String> {
        let of = Made::kind(inputs);
        self.made = None;
        let began = Instant::now();
        let generator = Generator::new(library, device, self.size, self.format, of.0, of.1, self.beside.is_some())?;
        let world = texture_of_ours(device, self.size, self.format, D3D12_RESOURCE_FLAG_NONE)?;
        let output = texture_of_ours(device, self.size, self.format, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS)?;
        let place = if self.beside.is_some() { "beside the engine's next frame" } else { "on the engine's queue" };
        tracing::info!("frame generation: {} for {:?} from {:?}, {place}, made in {} ms", generator.name, self.size, of.0, began.elapsed().as_millis());
        (self.made, self.fresh) = (Some(Made { generator, of, world, output, interface: None }), true);
        Ok(())
    }

    /// Records the making of the picture between the last one and `picture`, which is at home. `false`: there is none this time, for nobody
    /// knows the frame before. `apart`: only what comes before it; the generation itself is still to be recorded, for the frame of this number
    /// ([`Beside::generate`]).
    ///
    /// # Safety
    /// An open list of ours; the textures live until it has run.
    unsafe fn generate(
        &mut self,
        list: &ID3D12GraphicsCommandList7,
        picture: &ID3D12Resource,
        inputs: &between::Inputs,
        follows: bool,
        apart: bool,
    ) -> Result<(bool, Option<u64>), String> {
        let (Some(made), Some(eye)) = (&mut self.made, inputs.eye) else {
            self.fresh = true;
            return Ok((false, None));
        };
        let reset = self.fresh || inputs.anew || !follows;
        let of = Between {
            depth: &inputs.copies.depth,
            motion: &inputs.copies.motion,
            render: inputs.render,
            jitter: inputs.jitter,
            motion_scale: inputs.motion_scale,
            frame_ms: inputs.frame_ms,
            near_far: inputs.near_far,
            angle: inputs.angle,
            eye,
        };
        // SAFETY: the caller's.
        unsafe {
            barrier(list, &made.world, Use::Home, Use::CopiedInto);
            list.CopyResource(&made.world, picture);
            barrier(list, &made.world, Use::CopiedInto, Use::Home);
            let frame = made.generator.prepare(list, self.size, &of, reset)?;
            self.fresh = false;
            if apart {
                return Ok((!reset, Some(frame)));
            }
            made.generator.generate(list, self.size, [&made.world, &made.output], reset, frame)?;
        }
        Ok((!reset, None))
    }
}

/// All of a picture.
fn whole([width, height]: [u32; 2]) -> RECT {
    RECT { right: width as i32, bottom: height as i32, ..Default::default() }
}

/// Where a panel lies on a picture, if any of it does.
fn patch(pane: &Pane, size: [u32; 2]) -> Option<RECT> {
    let ([x, y], [width, height]) = (pane.at, pane.size);
    let (right, bottom) = ((x + width).min(size[0]), (y + height).min(size[1]));
    (x < right && y < bottom).then_some(RECT { left: x as i32, top: y as i32, right: right as i32, bottom: bottom as i32 })
}

/// A texture of ours in the card's memory, at home.
fn texture_of_ours(device: &ID3D12Device, size: [u32; 2], format: DXGI_FORMAT, flags: D3D12_RESOURCE_FLAGS) -> Result<ID3D12Resource, String> {
    let desc = D3D12_RESOURCE_DESC1 {
        Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
        Width: size[0].into(),
        Height: size[1],
        DepthOrArraySize: 1,
        MipLevels: 1,
        Format: format,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Flags: flags,
        ..Default::default()
    };
    created(device, &desc)
}

/// One that a texture can be copied into whole, and that shaders read as they read that.
pub(super) fn texture_like(device: &ID3D12Device, texture: &ID3D12Resource) -> Result<ID3D12Resource, String> {
    // SAFETY: a plain query.
    let of = unsafe { texture.GetDesc() };
    let desc = D3D12_RESOURCE_DESC1 {
        Dimension: of.Dimension,
        Width: of.Width,
        Height: of.Height,
        DepthOrArraySize: of.DepthOrArraySize,
        MipLevels: of.MipLevels,
        Format: of.Format,
        SampleDesc: of.SampleDesc,
        ..Default::default()
    };
    created(device, &desc)
}

/// A texture of ours for a program to write, of a width, a height and a format.
pub(super) fn texture_to_write(device: &ID3D12Device, (width, height, format): (u64, u32, i32)) -> Result<ID3D12Resource, String> {
    let desc = D3D12_RESOURCE_DESC1 {
        Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
        Width: width,
        Height: height,
        DepthOrArraySize: 1,
        MipLevels: 1,
        Format: DXGI_FORMAT(format),
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Flags: D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,
        ..Default::default()
    };
    created(device, &desc)
}

fn created(device: &ID3D12Device, desc: &D3D12_RESOURCE_DESC1) -> Result<ID3D12Resource, String> {
    let device: ID3D12Device10 = device.cast().map_err(err("a device that knows layouts"))?;
    let heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() };
    let mut made: Option<ID3D12Resource> = None;
    // SAFETY: a plain creation.
    unsafe { device.CreateCommittedResource3(&heap, D3D12_HEAP_FLAG_NONE, desc, D3D12_BARRIER_LAYOUT_COMMON, None, None, None, &mut made) }
        .map_err(|e| format!("a texture of {}x{} of format {}: {e}", desc.Width, desc.Height, desc.Format.0))?;
    made.ok_or_else(|| "no texture came back".into())
}

/// What a buffer of the window's, or a texture of ours, is used for.
#[derive(Clone, Copy)]
pub(super) enum Use {
    Shown,
    Target,
    CopiedFrom,
    CopiedInto,
    /// By a program of ours, which may read it too.
    Written,
    /// By anybody who reads it, as all textures between two lists (`layouts.rs`).
    Home,
}

impl Use {
    fn api(self) -> (D3D12_BARRIER_SYNC, D3D12_BARRIER_ACCESS, D3D12_BARRIER_LAYOUT) {
        match self {
            Use::Shown => (D3D12_BARRIER_SYNC_NONE, D3D12_BARRIER_ACCESS_NO_ACCESS, D3D12_BARRIER_LAYOUT_PRESENT),
            Use::Target => (D3D12_BARRIER_SYNC_RENDER_TARGET, D3D12_BARRIER_ACCESS_RENDER_TARGET, D3D12_BARRIER_LAYOUT_RENDER_TARGET),
            Use::CopiedFrom => (D3D12_BARRIER_SYNC_COPY, D3D12_BARRIER_ACCESS_COPY_SOURCE, D3D12_BARRIER_LAYOUT_COPY_SOURCE),
            Use::CopiedInto => (D3D12_BARRIER_SYNC_COPY, D3D12_BARRIER_ACCESS_COPY_DEST, D3D12_BARRIER_LAYOUT_COPY_DEST),
            Use::Written => (D3D12_BARRIER_SYNC_COMPUTE_SHADING, D3D12_BARRIER_ACCESS_UNORDERED_ACCESS, D3D12_BARRIER_LAYOUT_UNORDERED_ACCESS),
            Use::Home => (D3D12_BARRIER_SYNC_ALL, D3D12_BARRIER_ACCESS_COMMON, D3D12_BARRIER_LAYOUT_COMMON),
        }
    }
}

/// # Safety
/// An open list; `buffer` lives until it has run.
pub(super) unsafe fn barrier(list: &ID3D12GraphicsCommandList7, buffer: &ID3D12Resource, from: Use, to: Use) {
    let ((sync, access, layout), (next, wants, then)) = (from.api(), to.api());
    let one = [D3D12_TEXTURE_BARRIER {
        SyncBefore: sync,
        SyncAfter: next,
        AccessBefore: access,
        AccessAfter: wants,
        LayoutBefore: layout,
        LayoutAfter: then,
        // SAFETY: a borrowed pointer the barrier never releases.
        pResource: unsafe { std::mem::transmute_copy(buffer) },
        Subresources: D3D12_BARRIER_SUBRESOURCE_RANGE { IndexOrFirstMipLevel: u32::MAX, ..Default::default() },
        Flags: D3D12_TEXTURE_BARRIER_FLAG_NONE,
    }];
    let group = [D3D12_BARRIER_GROUP {
        Type: D3D12_BARRIER_TYPE_TEXTURE,
        NumBarriers: 1,
        Anonymous: D3D12_BARRIER_GROUP_0 { pTextureBarriers: one.as_ptr() },
    }];
    // SAFETY: the caller's.
    unsafe { list.Barrier(&group) };
}

/// Records a copy of `buffer`, which is to be copied from, into memory of the processor's.
///
/// # Safety
/// As [`barrier`].
unsafe fn read_back(
    device: &ID3D12Device,
    list: &ID3D12GraphicsCommandList7,
    buffer: &ID3D12Resource,
) -> Result<(ID3D12Resource, D3D12_SUBRESOURCE_FOOTPRINT), String> {
    let (mut at, mut bytes) = (D3D12_PLACED_SUBRESOURCE_FOOTPRINT::default(), 0);
    let mut to: Option<ID3D12Resource> = None;
    // SAFETY: questions about a live texture, a plain creation, and a copy of all of it into a buffer made for that.
    unsafe {
        device.GetCopyableFootprints(&buffer.GetDesc(), 0, 1, 0, Some(&mut at), None, None, Some(&mut bytes));
        let desc = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
            Width: bytes,
            Height: 1,
            DepthOrArraySize: 1,
            MipLevels: 1,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
            ..Default::default()
        };
        let heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_READBACK, ..Default::default() };
        device
            .CreateCommittedResource(&heap, D3D12_HEAP_FLAG_NONE, &desc, D3D12_RESOURCE_STATE_COPY_DEST, None, &mut to)
            .map_err(err("memory for a picture of the window"))?;
        let to = to.as_ref().ok_or("no memory for a picture of the window")?;
        let place = |r: &ID3D12Resource, kind, what| D3D12_TEXTURE_COPY_LOCATION {
            pResource: std::mem::transmute_copy(r),
            Type: kind,
            Anonymous: what,
        };
        let from = place(buffer, D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX, D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: 0 });
        let into = place(to, D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT, D3D12_TEXTURE_COPY_LOCATION_0 { PlacedFootprint: at });
        list.CopyTextureRegion(&into, 0, 0, 0, &from, None);
    }
    Ok((to.ok_or("no memory for a picture of the window")?, at.Footprint))
}

/// What is in memory of the processor's that the card wrote.
fn mapped(from: &ID3D12Resource) -> Result<Vec<u8>, String> {
    let mut p = std::ptr::null_mut();
    // SAFETY: the card is through with it (the caller waited); read within its size.
    unsafe {
        from.Map(0, None, Some(&mut p)).map_err(err("a picture of the window"))?;
        let bytes = std::slice::from_raw_parts(p.cast::<u8>(), from.GetDesc().Width as usize).to_vec();
        from.Unmap(0, None);
        Ok(bytes)
    }
}

// ---------------------------------------------------------------------------
// The panels
// ---------------------------------------------------------------------------

/// Memory of the processor's that the card reads a panel from.
struct Sheet {
    buffer: ID3D12Resource,
    /// Where it lies for the processor, and how many texels fit.
    at: *mut u32,
    texels: usize,
    has: Arc<Pane>,
    /// The present that read it last ([`Air`]); [`u64::MAX`]: the one that is made now.
    until: u64,
}

// SAFETY: `at` is the buffer's own memory, which anybody may write who has the sheet.
unsafe impl Send for Sheet {}

impl Sheet {
    /// Where the card finds `pane`; the card is through with every present up to `done`. A sheet has a panel for as long as that is shown; then
    /// another gets it.
    fn of(all: &mut Vec<Sheet>, device: &ID3D12Device, pane: &Arc<Pane>, done: u64) -> Result<u64, String> {
        // (The card reads as many as the size says, whether they are there or not.)
        if pane.texels.len() != pane.size.iter().map(|&n| n as usize).product::<usize>() {
            return Err(format!("{} texels for {:?}", pane.texels.len(), pane.size));
        }
        let i = match all.iter().position(|s| Arc::ptr_eq(&s.has, pane)) {
            Some(i) => i,
            None => {
                let texels = pane.texels.len();
                let free = all.iter().position(|s| s.until <= done && s.texels >= texels);
                let i = match free {
                    Some(i) => i,
                    None => {
                        // (One that is too small is of no use any more.)
                        all.retain(|s| s.until > done);
                        all.push(Sheet::new(device, texels, pane.clone())?);
                        all.len() - 1
                    }
                };
                // SAFETY: there is room for as many; nobody reads it now.
                unsafe { std::ptr::copy_nonoverlapping(pane.texels.as_ptr(), all[i].at, texels) };
                all[i].has = pane.clone();
                i
            }
        };
        all[i].until = u64::MAX;
        // SAFETY: a plain question.
        Ok(unsafe { all[i].buffer.GetGPUVirtualAddress() })
    }

    fn new(device: &ID3D12Device, texels: usize, has: Arc<Pane>) -> Result<Sheet, String> {
        let desc = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
            Width: 4 * texels.max(1) as u64,
            Height: 1,
            DepthOrArraySize: 1,
            MipLevels: 1,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
            ..Default::default()
        };
        let heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_UPLOAD, ..Default::default() };
        let (mut buffer, mut at): (Option<ID3D12Resource>, _) = (None, std::ptr::null_mut());
        // SAFETY: a plain creation; it stays mapped as long as it lives.
        unsafe {
            device
                .CreateCommittedResource(&heap, D3D12_HEAP_FLAG_NONE, &desc, D3D12_RESOURCE_STATE_GENERIC_READ, None, &mut buffer)
                .map_err(err("memory for a panel"))?;
            let buffer = buffer.ok_or("no memory for a panel")?;
            buffer.Map(0, Some(&D3D12_RANGE::default()), Some(&mut at)).map_err(err("memory for a panel"))?;
            Ok(Sheet { buffer, at: at.cast(), texels, has, until: 0 })
        }
    }
}

// ---------------------------------------------------------------------------
// The lists
// ---------------------------------------------------------------------------

/// One list, and what it needs until it has run.
struct Flight {
    allocator: ID3D12CommandAllocator,
    list: ID3D12GraphicsCommandList7,
    until: u64,
    pictures: Vec<Arc<Tex>>,
    /// Textures of ours that another list writes no more.
    kept: Vec<ID3D12Resource>,
    inputs: Option<between::Inputs>,
}

/// The present's lists.
/// `LARP_PC_RENDER_SHOWN_FILE=<file>`: a line for every picture with four times in microseconds: when the engine came with it, when its list was
/// sent, when the present was over, and when the card had drawn it. What the engine is late with need not be late on the screen.
struct Shown {
    to: std::sync::mpsc::Sender<(u64, [Instant; 3])>,
}

impl Shown {
    fn tell(air: &Air, times: [Instant; 3]) {
        static ON: OnceLock<Option<Mutex<Shown>>> = OnceLock::new();
        let start = || {
            let file = std::fs::File::create(std::env::var_os("LARP_PC_RENDER_SHOWN_FILE")?).ok()?;
            let (to, from) = std::sync::mpsc::channel::<(u64, [Instant; 3])>();
            let fence = air.fence.clone();
            let work = move || {
                use std::io::Write;
                let mut file = std::io::BufWriter::new(file);
                let mut first = None;
                for (n, times) in from {
                    // SAFETY: a fence of ours; without an event the call returns when the card has come to `n`.
                    let _ = unsafe { fence.SetEventOnCompletion(n, windows::Win32::Foundation::HANDLE::default()) };
                    let drawn = Instant::now();
                    let since = *first.get_or_insert(times[0]);
                    let us = |t: Instant| t.saturating_duration_since(since).as_micros();
                    let _ = writeln!(file, "{} {} {} {}", us(times[0]), us(times[1]), us(times[2]), us(drawn));
                    let _ = file.flush();
                }
            };
            std::thread::Builder::new().name("pc-shown".into()).spawn(work).ok()?;
            Some(Mutex::new(Shown { to }))
        };
        if let Some(shown) = ON.get_or_init(start) {
            let _ = shown.lock().unwrap_or_else(std::sync::PoisonError::into_inner).to.send((air.n, times));
        }
    }
}

struct Air {
    /// Of the queue the lists are for.
    kind: D3D12_COMMAND_LIST_TYPE,
    fence: ID3D12Fence,
    n: u64,
    all: Vec<Flight>,
}

impl Air {
    fn new(device: &ID3D12Device, kind: D3D12_COMMAND_LIST_TYPE) -> Result<Air, String> {
        // SAFETY: a plain creation.
        let fence = unsafe { device.CreateFence(0, D3D12_FENCE_FLAG_NONE) }.map_err(err("a fence for the present"))?;
        Ok(Air { kind, fence, n: 0, all: Vec::new() })
    }

    /// Until the card has come to `n`.
    fn wait(&self, n: u64) -> Result<(), String> {
        // SAFETY: a fence of ours. (Without an event the call itself waits.)
        unsafe {
            if self.fence.GetCompletedValue() < n {
                self.fence.SetEventOnCompletion(n, Default::default()).map_err(err("a present"))?;
            }
        }
        Ok(())
    }

    /// Until the card is through with all, the last present as well: it comes after its list, and has the window's buffer until it is done.
    fn settle(&mut self, queue: &ID3D12CommandQueue) -> Result<(), String> {
        self.n += 1;
        // SAFETY: a fence of ours.
        unsafe { queue.Signal(&self.fence, self.n) }.map_err(err("a present"))?;
        self.wait(self.n)
    }

    /// What `queue` gets from here on runs behind the last list of these.
    fn before(&self, queue: &ID3D12CommandQueue) -> Result<(), String> {
        // (Without one there is nothing to wait for.)
        if self.n > 0 {
            // SAFETY: a plain call, for a number whose signal is on its way.
            unsafe { queue.Wait(&self.fence, self.n) }.map_err(err("a present"))?;
        }
        Ok(())
    }

    /// An open list: its place.
    fn open(&mut self, device: &ID3D12Device) -> Result<usize, String> {
        // SAFETY: a plain query.
        let done = unsafe { self.fence.GetCompletedValue() };
        let oldest = (0..self.all.len()).min_by_key(|&i| self.all[i].until);
        let i = match oldest {
            Some(i) if self.all[i].until <= done || self.all.len() >= IN_THE_AIR => i,
            _ => {
                // SAFETY: plain creations. (A new list is open; it is closed so that both kinds begin alike.)
                let (allocator, list) = unsafe {
                    let allocator: ID3D12CommandAllocator =
                        device.CreateCommandAllocator(self.kind).map_err(err("memory for the present's list"))?;
                    let list: ID3D12GraphicsCommandList =
                        device.CreateCommandList(0, self.kind, &allocator, None).map_err(err("the present's list"))?;
                    list.Close().map_err(err("the present's list"))?;
                    (allocator, list.cast::<ID3D12GraphicsCommandList7>().map_err(err("a list that knows barriers"))?)
                };
                self.all.push(Flight { allocator, list, until: 0, pictures: Vec::new(), kept: Vec::new(), inputs: None });
                self.all.len() - 1
            }
        };
        self.wait(self.all[i].until)?;
        let f = &mut self.all[i];
        f.pictures.clear();
        f.kept.clear();
        f.inputs = None;
        // SAFETY: the card is through with both.
        unsafe {
            f.allocator.Reset().map_err(err("the present's list again"))?;
            f.list.Reset(&f.allocator, None).map_err(err("the present's list again"))?;
        }
        Ok(i)
    }

    /// The list at `i` goes to the card.
    fn fly(&mut self, i: usize, queue: &ID3D12CommandQueue) -> Result<(), String> {
        let f = &mut self.all[i];
        self.n += 1;
        f.until = self.n;
        // SAFETY: a list of ours, closed here; what it uses is kept with it.
        unsafe {
            f.list.Close().map_err(err("the present's list closes"))?;
            queue.ExecuteCommandLists(&[Some(f.list.cast().map_err(err("the present's list"))?)]);
            queue.Signal(&self.fence, self.n).map_err(err("a present"))
        }
    }
}

// ---------------------------------------------------------------------------
// The window's buffers
// ---------------------------------------------------------------------------

struct Chain {
    swap: IDXGISwapChain3,
    window: usize,
    size: [u32; 2],
    format: DXGI_FORMAT,
    /// A present need not wait for the screen's refresh (one of variable refresh follows it).
    tears: bool,
    views: ID3D12DescriptorHeap,
    targets: Vec<(ID3D12Resource, D3D12_CPU_DESCRIPTOR_HANDLE)>,
    /// As [`Laid::white`].
    white: f32,
    /// Intel's generation, if the buffers are its. (It goes behind them.)
    intel: Option<Intel>,
}

impl Chain {
    /// `intel`: the buffers are Intel's, for frames of this kind ([`xess::kind`]).
    fn new(device: &ID3D12Device, queue: &ID3D12CommandQueue, window: usize, size: [u32; 2], format: DXGI_FORMAT, intel: Option<u32>) -> Result<Chain, String> {
        let hwnd = HWND(window as *mut _);
        // SAFETY: plain creations for a window of this process.
        let mut chain = unsafe {
            let factory: IDXGIFactory5 = CreateDXGIFactory2(DXGI_CREATE_FACTORY_FLAGS(0)).map_err(err("a window's buffers"))?;
            let mut can = BOOL(0);
            let asked = factory.CheckFeatureSupport(DXGI_FEATURE_PRESENT_ALLOW_TEARING, (&raw mut can).cast(), size_of::<BOOL>() as u32);
            let tears = asked.is_ok() && can.as_bool() && !on("LARP_NO_TEARING");
            let desc = DXGI_SWAP_CHAIN_DESC1 {
                Width: size[0],
                Height: size[1],
                Format: format,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
                BufferCount: BUFFERS,
                SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
                Flags: flags(tears).0 as u32,
                ..Default::default()
            };
            let (swap, intel) = match intel {
                Some(kind) => steps::watch(&factory, device).and_then(|()| Intel::chain(device, queue, &factory, hwnd, &desc, kind)).map(|(swap, intel)| (swap, Some(intel)))?,
                None => {
                    let swap = factory.CreateSwapChainForHwnd(queue, hwnd, &desc, None, None).map_err(err("a window's buffers"))?;
                    (swap.cast::<IDXGISwapChain3>().map_err(err("a window's buffers"))?, None)
                }
            };
            // (Alt+Enter is the window's own affair: what DXGI makes of it shows nothing of a chain like this.)
            if let Err(e) = factory.MakeWindowAssociation(hwnd, DXGI_MWA_NO_ALT_ENTER) {
                tracing::warn!("PC renderer: DXGI still handles Alt+Enter: {e}");
            }
            let desc = D3D12_DESCRIPTOR_HEAP_DESC { Type: D3D12_DESCRIPTOR_HEAP_TYPE_RTV, NumDescriptors: BUFFERS, ..Default::default() };
            let views = device.CreateDescriptorHeap(&desc).map_err(err("views of a window's buffers"))?;
            Chain { swap, window, size, format, tears, views, targets: Vec::new(), white: 0.0, intel }
        };
        chain.take(device)?;
        tracing::info!(
            "PC renderer: the window shows {}x{} of format {}{}",
            size[0],
            size[1],
            format.0,
            if chain.past_refresh() { ", not held by the screen's refresh" } else { "" }
        );
        Ok(chain)
    }

    /// The buffers as they are now.
    fn take(&mut self, device: &ID3D12Device) -> Result<(), String> {
        // SAFETY: views of live buffers in a heap that has room for them.
        unsafe {
            let first = self.views.GetCPUDescriptorHandleForHeapStart().ptr;
            let step = device.GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_RTV) as usize;
            for i in 0..BUFFERS {
                let buffer: ID3D12Resource = self.swap.GetBuffer(i).map_err(err("a window's buffer"))?;
                let view = D3D12_CPU_DESCRIPTOR_HANDLE { ptr: first + step * i as usize };
                let desc = D3D12_RENDER_TARGET_VIEW_DESC { Format: self.format, ViewDimension: D3D12_RTV_DIMENSION_TEXTURE2D, ..Default::default() };
                device.CreateRenderTargetView(&buffer, Some(&desc), view);
                self.targets.push((buffer, view));
            }
        }
        window::shows(self.size);
        Ok(())
    }

    /// The engine's picture has another size or format. (The card is through with every present.)
    fn change(&mut self, device: &ID3D12Device, size: [u32; 2], format: DXGI_FORMAT) -> Result<(), String> {
        self.targets.clear();
        // SAFETY: nobody has a buffer any more.
        unsafe { self.swap.ResizeBuffers(BUFFERS, size[0], size[1], format, flags(self.tears)) }.map_err(err("a window's buffers in another size"))?;
        (self.size, self.format) = (size, format);
        self.take(device)?;
        tracing::info!("PC renderer: the window shows {}x{} of format {} now", size[0], size[1], format.0);
        Ok(())
    }

    /// Whether a present goes past the screen's refresh. Pictures larger than the screen the window is on now are left to the desktop, which makes them
    /// smaller.
    fn past_refresh(&self) -> bool {
        self.tears && !window::larger_than_screen(self.size)
    }

    fn present(&self) -> Result<(), String> {
        let (interval, how) = match (wants_refresh(), self.past_refresh()) {
            (true, _) => (1, DXGI_PRESENT(0)),
            (false, true) => (0, DXGI_PRESENT_ALLOW_TEARING),
            (false, false) => (0, DXGI_PRESENT(0)),
        };
        // SAFETY: the window's own buffers, which nothing draws into now but what was sent.
        unsafe { self.swap.Present(interval, how) }.ok().map_err(err("a present"))
    }
}

fn on(name: &str) -> bool {
    std::env::var(name).is_ok_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "on" | "true"))
}

/// `LARP_PC_RENDER_EVEN=<pictures>`: a present goes on when the card has drawn all pictures before it but the last so many less one. The card takes
/// each as long as the last, the processor does not: left to itself it is late with one frame and early with the next, and what moves in the
/// picture moves by those steps. Held to the card's steps it is even, and the picture is of a moment closer to when it is seen.
fn in_step() -> Option<u64> {
    static AHEAD: super::live::Live = super::live::Live::new("LARP_PC_RENDER_EVEN");
    // (As it is unless somebody says otherwise: `0` is off.)
    Some(AHEAD.get().unwrap_or(1)).filter(|&n| n != 0)
}

/// Every present waits for the screen's refresh (`LARP_VSYNC=1`).
fn wants_refresh() -> bool {
    static WANTS: super::live::Live = super::live::Live::new("LARP_VSYNC");
    WANTS.get() == Some(1)
}

fn flags(tears: bool) -> DXGI_SWAP_CHAIN_FLAG {
    if tears { DXGI_SWAP_CHAIN_FLAG_ALLOW_TEARING } else { DXGI_SWAP_CHAIN_FLAG(0) }
}

// ---------------------------------------------------------------------------
// The draw
// ---------------------------------------------------------------------------

/// A picture of the engine's.
struct Part<'a> {
    texture: &'a ID3D12Resource,
    format: DXGI_FORMAT,
    /// It is made for a screen in HDR.
    bright: bool,
}

/// What the window is to show.
struct Laid<'a> {
    /// As large as the window's buffer.
    under: Part<'a>,
    over: Option<Part<'a>>,
    /// On a screen in HDR: how bright white is that nobody made for it (nits). 0: the screen is none.
    white: f32,
    /// The picture's warm tint is taken out.
    filtered: bool,
}

struct Pass {
    signature: ID3D12RootSignature,
    /// Two views for each picture that is drawn, of which a list has two at the most.
    views: ID3D12DescriptorHeap,
    /// The pipelines for each format of a window: for the pictures, for a panel (true).
    made: Vec<((DXGI_FORMAT, bool), ID3D12PipelineState)>,
}

impl Pass {
    fn new(device: &ID3D12Device) -> Result<Pass, String> {
        let parameters = [
            D3D12_ROOT_PARAMETER1 {
                ParameterType: D3D12_ROOT_PARAMETER_TYPE_32BIT_CONSTANTS,
                Anonymous: D3D12_ROOT_PARAMETER1_0 { Constants: D3D12_ROOT_CONSTANTS { Num32BitValues: 6, ..Default::default() } },
                ShaderVisibility: D3D12_SHADER_VISIBILITY_PIXEL,
            },
            // A panel's texels.
            D3D12_ROOT_PARAMETER1 {
                ParameterType: D3D12_ROOT_PARAMETER_TYPE_SRV,
                Anonymous: D3D12_ROOT_PARAMETER1_0 { Descriptor: D3D12_ROOT_DESCRIPTOR1::default() },
                ShaderVisibility: D3D12_SHADER_VISIBILITY_PIXEL,
            },
        ];
        let stretch = [D3D12_STATIC_SAMPLER_DESC {
            Filter: D3D12_FILTER_MIN_MAG_MIP_LINEAR,
            AddressU: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
            AddressV: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
            AddressW: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
            MaxLOD: D3D12_FLOAT32_MAX,
            ShaderVisibility: D3D12_SHADER_VISIBILITY_PIXEL,
            ..Default::default()
        }];
        let desc = D3D12_VERSIONED_ROOT_SIGNATURE_DESC {
            Version: D3D_ROOT_SIGNATURE_VERSION_1_1,
            Anonymous: D3D12_VERSIONED_ROOT_SIGNATURE_DESC_0 {
                Desc_1_1: D3D12_ROOT_SIGNATURE_DESC1 {
                    NumParameters: parameters.len() as u32,
                    pParameters: parameters.as_ptr(),
                    NumStaticSamplers: 1,
                    pStaticSamplers: stretch.as_ptr(),
                    Flags: D3D12_ROOT_SIGNATURE_FLAG_CBV_SRV_UAV_HEAP_DIRECTLY_INDEXED,
                },
            },
        };
        // SAFETY: descriptions that live for the calls.
        unsafe {
            let mut blob = None;
            D3D12SerializeVersionedRootSignature(&desc, &mut blob, None).map_err(err("the present's root signature"))?;
            let blob = blob.ok_or("no root signature for the present")?;
            let bytes = std::slice::from_raw_parts(blob.GetBufferPointer().cast::<u8>(), blob.GetBufferSize());
            let heap = D3D12_DESCRIPTOR_HEAP_DESC {
                Type: D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,
                NumDescriptors: 2 * PICTURES,
                Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                ..Default::default()
            };
            Ok(Pass {
                signature: device.CreateRootSignature(0, bytes).map_err(err("the present's root signature"))?,
                views: device.CreateDescriptorHeap(&heap).map_err(err("views for the present"))?,
                made: Vec::new(),
            })
        }
    }

    fn pipeline(&mut self, device: &ID3D12Device, format: DXGI_FORMAT, pane: bool) -> Result<ID3D12PipelineState, String> {
        if let Some((_, p)) = self.made.iter().find(|(of, _)| *of == (format, pane)) {
            return Ok(p.clone());
        }
        let code = |c: &[u8]| D3D12_SHADER_BYTECODE { pShaderBytecode: c.as_ptr().cast(), BytecodeLength: c.len() };
        let mut desc = D3D12_GRAPHICS_PIPELINE_STATE_DESC {
            pRootSignature: ManuallyDrop::new(Some(self.signature.clone())),
            VS: code(CORNER),
            PS: code(if pane { PANE } else { TEXEL }),
            SampleMask: u32::MAX,
            RasterizerState: D3D12_RASTERIZER_DESC { FillMode: D3D12_FILL_MODE_SOLID, CullMode: D3D12_CULL_MODE_NONE, ..Default::default() },
            PrimitiveTopologyType: D3D12_PRIMITIVE_TOPOLOGY_TYPE_TRIANGLE,
            NumRenderTargets: 1,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            ..Default::default()
        };
        desc.RTVFormats[0] = format;
        let blend = &mut desc.BlendState.RenderTarget[0];
        blend.RenderTargetWriteMask = D3D12_COLOR_WRITE_ENABLE_ALL.0 as u8;
        if pane {
            // (Its colours are multiplied by how much it covers.)
            blend.BlendEnable = true.into();
            (blend.SrcBlend, blend.DestBlend, blend.BlendOp) = (D3D12_BLEND_ONE, D3D12_BLEND_INV_SRC_ALPHA, D3D12_BLEND_OP_ADD);
            (blend.SrcBlendAlpha, blend.DestBlendAlpha, blend.BlendOpAlpha) = (D3D12_BLEND_ZERO, D3D12_BLEND_ONE, D3D12_BLEND_OP_ADD);
        }
        // SAFETY: a description that lives for the call, with programs of ours.
        let made = unsafe { device.CreateGraphicsPipelineState::<ID3D12PipelineState>(&desc) };
        // SAFETY: the reference it took above, once.
        unsafe { ManuallyDrop::drop(&mut desc.pRootSignature) };
        let made = made.map_err(err("the present's pipeline"))?;
        self.made.push(((format, pane), made.clone()));
        Ok(made)
    }

    /// Lays a panel over what [`Self::draw`] has drawn; its texels are at `sheet` for the card. `white`: as [`Laid::white`].
    ///
    /// # Safety
    /// The list [`Self::draw`] was called with last, still open; the sheet lives until it has run.
    unsafe fn lay(
        &mut self,
        device: &ID3D12Device,
        list: &ID3D12GraphicsCommandList7,
        format: DXGI_FORMAT,
        pane: &Pane,
        sheet: u64,
        white: f32,
    ) -> Result<(), String> {
        let pipeline = self.pipeline(device, format, true)?;
        let ([x, y], [width, height]) = (pane.at, pane.size);
        let constants = [x, y, width, height, white.to_bits()];
        let room = RECT { left: x as i32, top: y as i32, right: (x + width) as i32, bottom: (y + height) as i32 };
        // SAFETY: the caller's.
        unsafe {
            list.SetPipelineState(&pipeline);
            list.SetGraphicsRoot32BitConstants(0, constants.len() as u32, constants.as_ptr().cast(), 0);
            list.SetGraphicsRootShaderResourceView(1, sheet);
            list.RSSetScissorRects(&[room]);
            list.DrawInstanced(3, 1, 0, 0);
        }
        Ok(())
    }

    /// Draws it into `target`, a buffer of `size` and `format`. `n`: the list's place, and [`IN_THE_AIR`] more for its second picture.
    ///
    /// # Safety
    /// An open list; the pictures lie as the renderer leaves them (`layouts.rs`), and live until it has run.
    #[allow(clippy::too_many_arguments)]
    unsafe fn draw(
        &mut self,
        device: &ID3D12Device,
        list: &ID3D12GraphicsCommandList7,
        n: u32,
        target: D3D12_CPU_DESCRIPTOR_HANDLE,
        size: [u32; 2],
        format: DXGI_FORMAT,
        laid: &Laid,
    ) -> Result<(), String> {
        // SAFETY: the caller's.
        unsafe { self.draw_in(device, list, n, target, (size, whole(size)), format, laid) }
    }

    /// [`Self::draw`] for a part of it.
    ///
    /// # Safety
    /// See there.
    #[allow(clippy::too_many_arguments)]
    unsafe fn draw_in(
        &mut self,
        device: &ID3D12Device,
        list: &ID3D12GraphicsCommandList7,
        n: u32,
        target: D3D12_CPU_DESCRIPTOR_HANDLE,
        (size, room): ([u32; 2], RECT),
        format: DXGI_FORMAT,
        laid: &Laid,
    ) -> Result<(), String> {
        const COVERED: u32 = 1;
        const UNDER_IS_PLAIN: u32 = 2;
        const OVER_IS_PLAIN: u32 = 4;
        const FILTERED: u32 = 8;
        let pipeline = self.pipeline(device, format, false)?;
        let slot = 2 * (n % PICTURES);
        // SAFETY: the caller's; the slots are this list's alone.
        unsafe {
            let first = self.views.GetCPUDescriptorHandleForHeapStart().ptr;
            let step = device.GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV) as usize;
            for (i, part) in [Some(&laid.under), laid.over.as_ref()].into_iter().enumerate() {
                let Some(part) = part else { continue };
                let desc = D3D12_SHADER_RESOURCE_VIEW_DESC {
                    Format: part.format,
                    ViewDimension: D3D12_SRV_DIMENSION_TEXTURE2D,
                    Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
                    Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 { Texture2D: D3D12_TEX2D_SRV { MipLevels: 1, ..Default::default() } },
                };
                let at = D3D12_CPU_DESCRIPTOR_HANDLE { ptr: first + step * (slot as usize + i) };
                device.CreateShaderResourceView(part.texture, Some(&desc), at);
            }
            let bright = laid.white > 0.0;
            let mut what = 0;
            if bright && !laid.under.bright {
                what |= UNDER_IS_PLAIN;
            }
            // (Not of one that is made for a bright screen: that has other numbers.)
            if laid.filtered && !laid.under.bright {
                what |= FILTERED;
            }
            if let Some(over) = &laid.over {
                what |= COVERED | if bright && !over.bright { OVER_IS_PLAIN } else { 0 };
            }
            let constants = [slot, slot + 1, what, laid.white.to_bits(), (size[0] as f32).to_bits(), (size[1] as f32).to_bits()];
            list.SetDescriptorHeaps(&[Some(self.views.clone())]);
            list.SetGraphicsRootSignature(&self.signature);
            list.SetPipelineState(&pipeline);
            list.SetGraphicsRoot32BitConstants(0, constants.len() as u32, constants.as_ptr().cast(), 0);
            list.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            list.RSSetViewports(&[D3D12_VIEWPORT { Width: size[0] as f32, Height: size[1] as f32, MaxDepth: 1.0, ..Default::default() }]);
            list.RSSetScissorRects(&[room]);
            list.OMSetRenderTargets(1, Some(&target), false, None);
            list.DrawInstanced(3, 1, 0, 0);
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Pictures of the window for the test scenes
// ---------------------------------------------------------------------------

/// For whoever asked for one ([`pictures`]).
pub(super) struct Asked;

impl Shots for Asked {
    fn wants(&self, frame: u64) -> bool {
        pictures::wanted(frame)
    }

    fn take(&self, frame: u64, shot: Shot) {
        let [width, height] = shot.size.map(|n| n as usize);
        let order = if shot.format == DXGI_FORMAT_B8G8R8A8_UNORM { [2, 1, 0] } else { [0, 1, 2] };
        let texels = plain(&shot).map(|rows| {
            let rows = rows.chunks(shot.pitch).take(height).flat_map(|row| row[..4 * width].chunks_exact(4));
            rows.flat_map(|t| order.map(|c| t[c])).collect()
        });
        let why = || format!("a picture of format {} is not written down", shot.format.0);
        pictures::give(frame, texels.map(|texels| (shot.size, texels)).ok_or_else(why));
    }
}

/// The picture with eight bits a colour, as an ordinary screen would show it.
fn plain(shot: &Shot) -> Option<Vec<u8>> {
    match shot.format {
        DXGI_FORMAT_R8G8B8A8_UNORM | DXGI_FORMAT_B8G8R8A8_UNORM => Some(shot.rows.clone()),
        DXGI_FORMAT_R10G10B10A2_UNORM => {
            let word = |w: &[u8]| {
                let w = u32::from_le_bytes([w[0], w[1], w[2], w[3]]);
                let c = [w & 1023, w >> 10 & 1023, w >> 20 & 1023].map(|c| f64::from(c) / 1023.0);
                let [r, g, b] = if shot.white > 0.0 { dimmed(c, f64::from(shot.white)) } else { c }.map(|c| (c * 255.0).round() as u8);
                [r, g, b, 255]
            };
            Some(shot.rows.chunks_exact(4).flat_map(word).collect())
        }
        _ => None,
    }
}

/// A colour for a screen in HDR as an ordinary one shows it, where white is `white` nits: brighter ones are white.
fn dimmed(c: [f64; 3], white: f64) -> [f64; 3] {
    let nits = c.map(|c| {
        let p = c.powf(1.0 / 78.84375);
        10000.0 * ((p - 0.8359375).max(0.0) / (18.8515625 - 18.6875 * p)).powf(1.0 / 0.1593017578125)
    });
    // BT.2020 to BT.709.
    const NARROW: [[f64; 3]; 3] = [[1.6604910, -0.5876411, -0.0728499], [-0.1245505, 1.1328999, -0.0083494], [-0.0181508, -0.1005789, 1.1187297]];
    NARROW.map(|row| (row.iter().zip(nits).map(|(m, n)| m * n).sum::<f64>() / white).clamp(0.0, 1.0).powf(1.0 / 2.2))
}

#[cfg(test)]
#[path = "screen_tests.rs"]
mod tests;
