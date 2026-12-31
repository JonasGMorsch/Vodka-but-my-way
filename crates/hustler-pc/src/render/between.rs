//! What frame generation needs of a frame besides its picture (the player's "Frame generation"; `docs/PC_RENDER.md`, "Frame generation").
//!
//! A picture between two of the engine's is made of both, of how far everything is from the eye and of how it moved. The last two are there when the
//! engine calls for its upscaler ([`super::hooks::upscaler`]) and not any more when it presents: their memory is something else's by then. So they are
//! copied there, into textures of ours, and what the engine says of the frame is written down ([`note`]). The present ([`super::screen`]) comes on
//! another thread, and the next frame may be recorded before it: what is noted belongs to the list it was recorded into, and counts from when that
//! list is sent ([`sent`]).
//!
//! The upscaler is not told where the camera is. The engine keeps that in a record it takes the upscaler's planes and angle from: where the two do
//! not agree, or the record holds no camera, nothing is generated for the frame.
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Instant;

use windows::Win32::Graphics::Direct3D12::*;
use windows::core::Interface;

use super::fidelityfx::{Dispatch, Eye};
use super::screen::{Use, barrier, texture_like};
use super::recorder::Lists;
use super::submit::lock;
use super::xess;

/// Frames whose copies the card may still be at: one that is shown, one that waits, one that is recorded.
const COPIES: usize = 3;
/// Frames that are recorded and not sent. (One, as a rule; what is never sent must not pile up.)
const UNSENT: usize = 4;

static WANTED: AtomicBool = AtomicBool::new(false);
static INTELS: AtomicBool = AtomicBool::new(false);

/// The flags the engine's upscaler was made with last ([`TOLD`] beside them): frames to come have these.
static FLAGS: AtomicU32 = AtomicU32::new(0);
const TOLD: u32 = 1 << 31;

pub(super) fn upscaler_made(flags: u32) {
    FLAGS.store(flags | TOLD, Relaxed);
}

/// The flags of the first frame that is to come, as far as they are known. (The engine makes its upscaler with its menu.)
pub(super) fn to_come() -> Option<u32> {
    let flags = FLAGS.load(Relaxed);
    (flags & TOLD != 0).then_some(flags & !TOLD)
}

/// Who makes the pictures.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Maker {
    Amd,
    Intel,
}

/// The player wants generated pictures, or does not any more.
pub(crate) fn want(on: bool) {
    if WANTED.swap(on, Relaxed) != on {
        tracing::info!("frame generation: {}", if on { "wanted" } else { "off" });
    }
}

/// The player wants them made by Intel's library (else by AMD's).
pub(crate) fn by_intel(yes: bool) {
    INTELS.store(yes, Relaxed);
}

/// Who made the pictures of the last present (0: nobody).
static SHOWN: AtomicU32 = AtomicU32::new(0);

pub(super) fn shows(by: Option<Maker>) {
    SHOWN.store(by.map_or(0, |by| by as u32 + 1), Relaxed);
}

/// Frames without a generated picture since the last with one.
static ALONE: AtomicU32 = AtomicU32::new(u32::MAX);

/// A frame goes to the window, with a generated picture before it or without.
pub(super) fn goes(with: bool) {
    let _ = ALONE.fetch_update(Relaxed, Relaxed, |n| Some(if with { 0 } else { n.saturating_add(1) }));
}

/// The window gets two pictures for a frame now. (In the map there are none between, and a frame is one picture of the screen's at once, not when a
/// measured rate has seen it, a second or two later. One frame without, as behind a jump, is no reason yet.)
pub(super) fn paired() -> bool {
    ALONE.load(Relaxed) < 3
}

/// For the menu: whether AMD's library and Intel's can make pictures here, and whether Intel's makes them now (none: nobody does).
pub(crate) fn makers() -> ([bool; 2], Option<bool>) {
    let now = SHOWN.load(Relaxed);
    ([super::hooks::upscaler::generates().is_some(), xess::there()], (now != 0).then_some(now == Maker::Intel as u32 + 1))
}

/// Who makes them, if there are to be any: the player wants them, and there is somebody who can.
pub(super) fn maker() -> Option<Maker> {
    if !WANTED.load(Relaxed) {
        return None;
    }
    if INTELS.load(Relaxed) && xess::there() {
        return Some(Maker::Intel);
    }
    super::hooks::upscaler::generates().map(|_| Maker::Amd)
}

/// `LARP_FRAME_GENERATION_SHOTS=1`: a scene's shots have three pictures one below the other: the frame before, the generated one, the frame itself.
pub(super) fn shots() -> bool {
    static ASKED: OnceLock<bool> = OnceLock::new();
    *ASKED.get_or_init(|| std::env::var("LARP_FRAME_GENERATION_SHOTS").is_ok_and(|v| v.trim() == "1"))
}

/// Copies of a frame's depth and motion.
pub(super) struct Copies {
    pub(super) depth: ID3D12Resource,
    pub(super) motion: ID3D12Resource,
    like: [(u64, u32, i32); 2],
}

// SAFETY: D3D12 resources are free-threaded.
unsafe impl Send for Copies {}
// SAFETY: as above.
unsafe impl Sync for Copies {}

#[cfg(test)]
impl Copies {
    pub(super) fn of(depth: ID3D12Resource, motion: ID3D12Resource) -> Copies {
        let like = [like(&depth), like(&motion)];
        Copies { depth, motion, like }
    }
}

/// What is known of a frame.
#[derive(Clone)]
pub(super) struct Inputs {
    pub(super) copies: Arc<Copies>,
    /// The flags the engine's upscaler was made with, and the most it is given.
    pub(super) flags: u32,
    pub(super) largest: [u32; 2],
    pub(super) render: [u32; 2],
    pub(super) jitter: [f32; 2],
    pub(super) motion_scale: [f32; 2],
    pub(super) frame_ms: f32,
    pub(super) near_far: [f32; 2],
    pub(super) angle: f32,
    /// The width by the height.
    pub(super) aspect: f32,
    /// It has nothing to do with the frame before.
    pub(super) anew: bool,
    /// None: nobody knows where the camera is.
    pub(super) eye: Option<Eye>,
}

#[derive(Default)]
struct Notes {
    /// By the list they were recorded into.
    recorded: Vec<(usize, Inputs)>,
    sent: Option<Inputs>,
    ring: Vec<Arc<Copies>>,
    next: usize,
    /// Copies nobody makes any more, since when: the card may still be at them.
    gone: Vec<(Instant, Arc<Copies>)>,
}

static NOTES: Mutex<Notes> =
    Mutex::new(Notes { recorded: Vec::new(), sent: None, ring: Vec::new(), next: 0, gone: Vec::new() });
/// There is something recorded that is not sent: [`sent`] is called for every list there is.
static UNSENT_YET: AtomicBool = AtomicBool::new(false);

fn like(texture: &ID3D12Resource) -> (u64, u32, i32) {
    // SAFETY: a plain query.
    let desc = unsafe { texture.GetDesc() };
    (desc.Width, desc.Height, desc.Format.0)
}

impl Notes {
    fn copies(&mut self, device: &ID3D12Device, depth: &ID3D12Resource, motion: &ID3D12Resource) -> Result<Arc<Copies>, String> {
        let want = [like(depth), like(motion)];
        if self.ring.iter().any(|c| c.like != want) {
            self.let_go();
        }
        if self.ring.len() < COPIES {
            let made = Copies { depth: texture_like(device, depth)?, motion: texture_like(device, motion)?, like: want };
            self.ring.push(Arc::new(made));
            return Ok(self.ring[self.ring.len() - 1].clone());
        }
        self.next = (self.next + 1) % COPIES;
        Ok(self.ring[self.next].clone())
    }

    fn let_go(&mut self) {
        let now = Instant::now();
        self.gone.extend(self.ring.drain(..).map(|c| (now, c)));
        self.next = 0;
    }
}

/// Records the copies of an upscaled frame's depth and motion, which are at home, into `list`, and notes what the engine says of the frame.
///
/// # Safety
/// An open list of ours; the textures live until it has run. The caller is the thread of the engine's that records it.
pub(super) unsafe fn note(
    device: &ID3D12Device,
    lists: &dyn Lists,
    list: &ID3D12GraphicsCommandList7,
    [depth, motion]: [&ID3D12Resource; 2],
    of: &Dispatch,
    (flags, largest): (u32, [u32; 2]),
    camera: Option<Camera>,
) -> Result<[ID3D12Resource; 2], String> {
    let mut notes = lock(&NOTES);
    notes.gone.retain(|(when, _)| !lists.through(*when));
    let copies = notes.copies(device, depth, motion)?;
    // SAFETY: the caller's; ours live as long as the ring or a note has them, and beyond that until the card is through ([`Notes::gone`]).
    unsafe {
        for (from, to) in [(depth, &copies.depth), (motion, &copies.motion)] {
            barrier(list, to, Use::Home, Use::CopiedInto);
            list.CopyResource(to, from);
            barrier(list, to, Use::CopiedInto, Use::Home);
        }
    }
    let eye = camera.as_ref().and_then(|c| c.eye(of.near_far, of.angle));
    static FIRST: std::sync::Once = std::sync::Once::new();
    FIRST.call_once(|| {
        tracing::info!(
            "frame generation: the first frame: {:?} drawn, jitter {:?}, motion times {:?}, {} ms, planes {:?}, angle {}, flags {flags:#x}; the engine's record says {camera:?}, taken: {}",
            of.render, of.jitter, of.motion_scale, of.frame_ms, of.near_far, of.angle, eye.is_some()
        );
    });
    let ours = [copies.depth.clone(), copies.motion.clone()];
    let inputs = Inputs {
        copies,
        flags,
        largest,
        render: of.render,
        jitter: of.jitter,
        motion_scale: of.motion_scale,
        frame_ms: of.frame_ms,
        near_far: of.near_far,
        angle: of.angle,
        aspect: of.output[0] as f32 / of.output[1].max(1) as f32,
        anew: of.reset != 0,
        eye,
    };
    if notes.recorded.len() >= UNSENT {
        notes.recorded.remove(0);
    }
    notes.recorded.push((list.as_raw() as usize, inputs));
    UNSENT_YET.store(true, Relaxed);
    Ok(ours)
}

/// Nothing is generated: the copies of before go once the card is through with them.
pub(super) fn rest(lists: &dyn Lists) {
    let mut notes = lock(&NOTES);
    if !notes.ring.is_empty() {
        notes.let_go();
        notes.recorded.clear();
        notes.sent = None;
        UNSENT_YET.store(false, Relaxed);
    }
    if !notes.gone.is_empty() {
        notes.gone.retain(|(when, _)| !lists.through(*when));
    }
}

/// A list of ours goes to the card.
pub(super) fn sent(list: &ID3D12GraphicsCommandList7) {
    if !UNSENT_YET.load(Relaxed) {
        return;
    }
    let mut notes = lock(&NOTES);
    let Some(at) = notes.recorded.iter().position(|(of, _)| *of == list.as_raw() as usize) else { return };
    let (_, mut inputs) = notes.recorded.remove(at);
    // (A frame that was never shown: the motion of this one begins at it, and not at the last that was.)
    inputs.anew |= notes.sent.is_some();
    notes.sent = Some(inputs);
    UNSENT_YET.store(!notes.recorded.is_empty(), Relaxed);
}

/// What is known of the frame that is presented now: none if nothing was upscaled for it.
pub(super) fn taken() -> Option<Inputs> {
    lock(&NOTES).sent.take()
}

/// The engine's record of the camera it draws with.
#[derive(Clone, Copy, Debug)]
pub(super) struct Camera {
    /// To the right, up and back, each one long, and its place in the world.
    rows: [[f32; 4]; 4],
    /// The nearest and the farthest it sees, the angle from the lowest to the highest (degrees), the width by the height.
    planes: [f32; 4],
}

impl Camera {
    /// The one the calling thread draws with.
    ///
    /// # Safety
    /// The program of this build is mapped at `base` and runs, and the calling thread is one of its.
    pub(super) unsafe fn now(base: usize) -> Option<Camera> {
        static PLACES: OnceLock<Option<larp_game::hooks::Viewports>> = OnceLock::new();
        let v = PLACES.get_or_init(|| larp_game::hooks::hooks(crate::title::BUILD).and_then(|h| h.viewports)).as_ref()?;
        let block = crate::engine::thread_block();
        if block == 0 {
            return None;
        }
        // SAFETY: the thread's block of this program, and globals of its; the number is one of the records'.
        unsafe {
            let flags = ((block + v.thread_flags) as *const u32).read_unaligned();
            let index = ((base + v.index[usize::from(flags & v.thread_mask != 0)]) as *const i32).read_volatile();
            if !(0..16).contains(&index) {
                return None;
            }
            let record = base + v.table + index as usize * v.record;
            let rows = ((record + v.camera) as *const [[f32; 4]; 4]).read_volatile();
            let planes = ((record + v.perspective) as *const [f32; 4]).read_volatile();
            Some(Camera { rows, planes })
        }
    }

    /// Where the eye is, if this is the camera an upscaler was told of with these planes and this angle (radians).
    pub(super) fn eye(&self, near_far: [f32; 2], angle: f32) -> Option<Eye> {
        let row = |i: usize| [self.rows[i][0], self.rows[i][1], self.rows[i][2]];
        let [right, up, back, at] = [0, 1, 2, 3].map(row);
        let dot = |a: [f32; 3], b: [f32; 3]| a.iter().zip(b).map(|(a, b)| a * b).sum::<f32>();
        let square = [right, up, back].iter().all(|&a| (dot(a, a) - 1.0).abs() < 0.02)
            && [(right, up), (up, back), (back, right)].iter().all(|&(a, b)| dot(a, b).abs() < 0.02);
        let close = |a: f32, b: f32| (a - b).abs() <= 1e-3 * a.abs().max(b.abs());
        let [near, far, degrees, _] = self.planes;
        // (Which of the two is first depends on which way round the depth is; the farther may be any number for one without an end.)
        let same = close(near.min(far), near_far[0].min(near_far[1])) && close(degrees.to_radians(), angle);
        let sound = at.iter().all(|v| v.is_finite()) && square && same;
        sound.then(|| Eye { at, up, right, forward: back.map(|v| -v) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn camera() -> Camera {
        // Turned by 30 degrees around what is up.
        let (s, c) = (0.5, 0.866_025_4);
        Camera { rows: [[c, s, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [s, -c, 0.0, 0.0], [100.0, -2000.0, 30.0, 1.0]], planes: [0.1, 8000.0, 50.0, 16.0 / 9.0] }
    }

    #[test]
    fn the_eye_looks_along_what_is_not_behind_it() {
        let eye = camera().eye([8000.0, 0.1], 50.0f32.to_radians()).unwrap();
        assert_eq!((eye.at, eye.up), ([100.0, -2000.0, 30.0], [0.0, 0.0, 1.0]));
        assert_eq!((eye.right, eye.forward), ([0.866_025_4, 0.5, 0.0], [-0.5, 0.866_025_4, -0.0]));
        // One without an end is the same camera.
        assert!(camera().eye([f32::MAX, 0.1], 50.0f32.to_radians()).is_some());
    }

    #[test]
    fn a_record_of_something_else_is_no_camera() {
        let angle = 50.0f32.to_radians();
        assert!(camera().eye([8000.0, 0.1], 60.0f32.to_radians()).is_none(), "another angle");
        assert!(camera().eye([8000.0, 0.2], angle).is_none(), "another plane");
        let mut c = camera();
        c.rows[0][0] = 2.0;
        assert!(c.eye([8000.0, 0.1], angle).is_none(), "an axis that is too long");
        let mut c = camera();
        c.rows[3][1] = f32::NAN;
        assert!(c.eye([8000.0, 0.1], angle).is_none(), "nowhere");
        assert!(Camera { rows: [[0.0; 4]; 4], planes: [0.0; 4] }.eye([0.0; 2], 0.0).is_none(), "nothing written yet");
    }

    #[test]
    fn without_somebody_who_makes_them_none_are_wanted() {
        want(true);
        assert_eq!(maker(), None);
        want(false);
        assert!(taken().is_none());
    }
}
