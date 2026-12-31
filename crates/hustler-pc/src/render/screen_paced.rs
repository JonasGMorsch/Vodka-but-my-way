//! Frame generation's pictures shown at even times.
//!
//! The generated picture and the engine's are ready almost together, and are to be seen half a frame apart. Were they presented from the engine's own
//! queue, each present would wait there for what the card has of the next frame: sent evenly, they came to the screen in pairs (measured in our build
//! of Sauce: 0.5 and 25.6 ms apart in turn). So the window's buffers belong to a second queue here, of high priority, that runs nothing but copies into
//! them and presents ([`Show`]). The engine's thread draws both pictures into textures of ours ([`Set`]) on its queue and leaves them in a line; a
//! thread takes them from there once the card has made them, and shows each a step after the one before ([`due`]). Each is copied ahead of its time.
//!
//! Intel's library makes the picture between and keeps the two apart by itself, but counts the time from the present on, and does its work on the
//! queue of the window's buffers. Presented from the engine's queue, or before the card had drawn the frame, its pictures came in pairs as well (0.3
//! and 21 ms apart in turn). So its buffers belong to such a queue too, and the thread presents a frame once it is drawn ([`Show::by_intel`]).
//!
//! (Only the queue a window's buffers were made on may write them: another's write removes the device.)
use std::collections::VecDeque;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use super::*;

/// Frames that may wait behind the one that is shown before the engine's present waits. Without one the engine loses a fifth of its frames, and each
/// more is a frame that what the pad does shows later.
const AHEAD: usize = 1;
/// A frame that took less or more than this has nothing to do with the next: the game stood still, or loads.
const STEPS: [Duration; 2] = [Duration::from_millis(4), Duration::from_millis(160)];
/// Windows wakes a thread somewhat late: the end of a wait is not slept.
const AWAKE: Duration = Duration::from_micros(1500);
/// How often the log hears how even the pictures are.
const SAID: Duration = Duration::from_secs(10);

/// Pictures the window has shown a second lately, generated ones too (0: there are none), as the bits of an `f32`.
static RATE: AtomicU32 = AtomicU32::new(0);

/// How many pictures the window shows a second, if some of them are generated.
pub(crate) fn rate() -> Option<f32> {
    Some(f32::from_bits(RATE.load(Relaxed))).filter(|&r| r > 0.0)
}

/// The two pictures of a frame as the window is to show them: the generated one and the engine's. For Intel's library the first is the engine's
/// without what lies over it.
pub(super) type Set = [Drawn; 2];

/// Counts what the window shows, for [`rate`].
pub(super) struct Counted {
    since: Instant,
    shown: u32,
    generated: u32,
}

impl Counted {
    pub(super) fn new(now: Instant) -> Counted {
        Counted { since: now, shown: 0, generated: 0 }
    }

    pub(super) fn add(&mut self, now: Instant, shown: u32, generated: u32) {
        (self.shown, self.generated) = (self.shown + shown, self.generated + generated);
        let gone = now.saturating_duration_since(self.since);
        if gone >= Duration::from_secs(1) {
            // (Without generated ones there is nothing to say that the engine's rate does not.)
            let rate = if self.generated == 0 { 0.0 } else { self.shown as f32 / gone.as_secs_f32() };
            RATE.store(rate.to_bits(), Relaxed);
            // (Not a new one: when the old one goes there is no rate any more.)
            (self.since, self.shown, self.generated) = (now, 0, 0);
        }
    }
}

impl Drop for Counted {
    fn drop(&mut self) {
        RATE.store(0, Relaxed);
    }
}

/// A frame of the engine's whose pictures are to be shown.
pub(super) struct Frame {
    pub(super) set: Arc<Set>,
    /// For Intel's library: the second picture is the first but in these places, and is drawn there alone. None: all of it is.
    pub(super) patches: Option<Vec<RECT>>,
    /// There is a generated one.
    pub(super) both: bool,
    /// When the card has made them, by the fence of the engine's side.
    pub(super) made: u64,
    /// From one picture to the next.
    pub(super) step: Duration,
    /// What Intel's library is told of it. (None: nothing is known, or the library is AMD's.)
    pub(super) inputs: Option<between::Inputs>,
    /// When its tick began ([`late`]).
    pub(super) input: Option<Instant>,
}

#[derive(Default)]
struct Line {
    frames: VecDeque<Frame>,
    /// The thread has one in hand.
    showing: bool,
    /// The line is to be empty soon: no waits, and the engine's pictures only.
    hurry: bool,
    over: bool,
    failed: Option<String>,
}

/// The window's buffers and the queue they belong to.
struct Show {
    chain: Chain,
    queue: ID3D12CommandQueue,
    air: Air,
}

impl Show {
    /// Copies a picture of ours, which the card has made, into the window's next buffer, and waits for that.
    fn copy(&mut self, device: &ID3D12Device, picture: &ID3D12Resource) -> Result<(), String> {
        let n = self.air.open(device)?;
        let list = self.air.all[n].list.clone();
        // SAFETY: a plain query.
        let turn = unsafe { self.chain.swap.GetCurrentBackBufferIndex() } as usize;
        // SAFETY: an open list of ours, two textures of one size and format that outlive it.
        unsafe { copied(&list, &self.chain.targets[turn].0, picture) };
        self.air.fly(n, &self.queue)?;
        self.air.wait(self.air.n)
    }

    /// Presents a frame the card has drawn through Intel's library: how many pictures the window gets for it.
    fn by_intel(&mut self, device: &ID3D12Device, frame: &Frame) -> Result<u32, String> {
        let intel = self.chain.intel.as_mut().ok_or("the window's buffers are not Intel's")?;
        let began = Instant::now();
        intel.begin();
        late::part(late::Part::Xell, began);
        let n = self.air.open(device)?;
        let list = self.air.all[n].list.clone();
        // SAFETY: a plain query.
        let turn = unsafe { self.chain.swap.GetCurrentBackBufferIndex() } as usize;
        let [bare, whole] = &*frame.set;
        // SAFETY: an open list of ours, textures of the frame's, which is there until the list has run.
        let told = unsafe {
            match &frame.patches {
                Some(patches) => patched(&list, &self.chain.targets[turn].0, &bare.texture, &whole.texture, patches),
                None => copied(&list, &self.chain.targets[turn].0, &whole.texture),
            }
            match &frame.inputs {
                Some(inputs) => intel.tell(&list, inputs, &bare.texture, self.chain.size),
                None => intel.pause(),
            }
        };
        self.air.fly(n, &self.queue)?;
        self.air.wait(self.air.n)?;
        steps::every(frame.step);
        intel.before_present();
        let both = intel.on();
        steps::comes(both);
        let began = Instant::now();
        self.chain.present()?;
        late::part(late::Part::Present, began);
        late::presented(began.elapsed());
        let shown = self.chain.intel.as_mut().map_or(Ok(1), Intel::after_present);
        steps::came(both, *shown.as_ref().unwrap_or(&1));
        told.and(shown)
    }
}

/// Copies a picture at home into a buffer of the window's.
///
/// # Safety
/// An open list; two live textures of one size and format.
unsafe fn copied(list: &ID3D12GraphicsCommandList7, buffer: &ID3D12Resource, picture: &ID3D12Resource) {
    // SAFETY: the caller's.
    unsafe {
        barrier(list, buffer, Use::Shown, Use::CopiedInto);
        barrier(list, picture, Use::Home, Use::CopiedFrom);
        list.CopyResource(buffer, picture);
        barrier(list, picture, Use::CopiedFrom, Use::Home);
        barrier(list, buffer, Use::CopiedInto, Use::Shown);
    }
}

/// [`copied`], with these parts out of another picture (at home, of the same size and format).
///
/// # Safety
/// As there; the parts lie on the picture.
pub(super) unsafe fn patched(list: &ID3D12GraphicsCommandList7, buffer: &ID3D12Resource, picture: &ID3D12Resource, other: &ID3D12Resource, parts: &[RECT]) {
    // SAFETY: borrowed pointers nobody releases; the caller's.
    unsafe {
        let place = |r: &ID3D12Resource| D3D12_TEXTURE_COPY_LOCATION { pResource: std::mem::transmute_copy(r), Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX, ..Default::default() };
        barrier(list, buffer, Use::Shown, Use::CopiedInto);
        barrier(list, picture, Use::Home, Use::CopiedFrom);
        list.CopyResource(buffer, picture);
        barrier(list, picture, Use::CopiedFrom, Use::Home);
        if !parts.is_empty() {
            barrier(list, other, Use::Home, Use::CopiedFrom);
            // (The second write goes behind the first.)
            barrier(list, buffer, Use::CopiedInto, Use::CopiedInto);
            for p in parts {
                let part = D3D12_BOX { left: p.left as u32, top: p.top as u32, front: 0, right: p.right as u32, bottom: p.bottom as u32, back: 1 };
                list.CopyTextureRegion(&place(buffer), part.left, part.top, 0, &place(other), Some(&part));
            }
            barrier(list, other, Use::CopiedFrom, Use::Home);
        }
        barrier(list, buffer, Use::CopiedInto, Use::Shown);
    }
}

impl Drop for Show {
    fn drop(&mut self) {
        let _ = self.air.settle(&self.queue);
        steps::as_they_come();
    }
}

struct Shared {
    line: Mutex<Line>,
    told: Condvar,
    show: Mutex<Show>,
    /// The pictures between two that Intel's library has shown and nobody has asked for yet.
    generated: AtomicU64,
}

/// The window, whose pictures a thread shows.
pub(super) struct Paced {
    device: ID3D12Device,
    shared: Arc<Shared>,
    thread: Option<JoinHandle<()>>,
}

/// The rank of the queue the pictures are shown from. `LARP_XEFG_QUEUE_PRIORITY=normal`: as all others. An RX 6800 works on four compute queues at once
/// beside the drawing, but on no more than two normal ones beside one of a higher rank: the next waits for a whole packet of another (measured off the game,
/// `queues_side.rs`), and the engine's own dispatches beside the drawing stood so for the 6 ms of a picture between.
fn rank(computes: bool) -> D3D12_COMMAND_QUEUE_PRIORITY {
    let normal = computes && std::env::var("LARP_XEFG_QUEUE_PRIORITY").is_ok_and(|v| v.trim().eq_ignore_ascii_case("normal"));
    if normal { D3D12_COMMAND_QUEUE_PRIORITY_NORMAL } else { D3D12_COMMAND_QUEUE_PRIORITY_HIGH }
}

impl Paced {
    /// `made`: the fence [`Frame::made`] counts by. `intel`: its library makes the pictures between, for frames of this kind ([`xess::kind`]). Nobody
    /// else has buffers of the window.
    pub(super) fn new(
        device: &ID3D12Device,
        made: ID3D12Fence,
        window: usize,
        size: [u32; 2],
        format: DXGI_FORMAT,
        intel: Option<u32>,
    ) -> Result<Paced, String> {
        // (Intel's pictures between are dispatches only: on a compute queue the engine's drawing goes on beside them. `LARP_XEFG_QUEUE=graphics`: not so.)
        let computes = intel.is_some() && std::env::var("LARP_XEFG_QUEUE").as_deref() != Ok("graphics") && xess::there() && super::super::INTEL_COMPUTES.get().is_some_and(|make| make(device));
        let kind = if computes { D3D12_COMMAND_LIST_TYPE_COMPUTE } else { D3D12_COMMAND_LIST_TYPE_DIRECT };
        let place = if rank(computes) == D3D12_COMMAND_QUEUE_PRIORITY_NORMAL { "normal" } else { "high" };
        tracing::info!("frame generation: shown from a {} queue of {place} rank", if computes { "compute" } else { "graphics" });
        let desc = D3D12_COMMAND_QUEUE_DESC { Type: kind, Priority: rank(computes).0, ..Default::default() };
        // SAFETY: a plain creation.
        let queue: ID3D12CommandQueue = unsafe { device.CreateCommandQueue(&desc) }.map_err(err("a queue to show from"))?;
        let chain = Chain::new(device, &queue, window, size, format, intel)?;
        let show = Show { chain, queue, air: Air::new(device, kind)? };
        let shared = Arc::new(Shared { line: Mutex::default(), told: Condvar::new(), show: Mutex::new(show), generated: AtomicU64::new(0) });
        let work = {
            let (shared, device) = (shared.clone(), device.clone());
            move || work(&shared, &device, &made, intel.is_some())
        };
        let thread = std::thread::Builder::new().name("pc-shows".into()).spawn(work).map_err(|e| format!("a thread that shows pictures: {e}"))?;
        Ok(Paced { device: device.clone(), shared, thread: Some(thread) })
    }

    /// The pictures between two that Intel's library has shown since the last call.
    pub(super) fn generated(&self) -> u64 {
        self.shared.generated.swap(0, Relaxed)
    }

    /// A frame joins the line. The call waits while that is long, and says for how long it did. An error is one of the frames before.
    pub(super) fn give(&self, frame: Frame) -> Result<Duration, String> {
        let began = Instant::now();
        let mut line = lock(&self.shared.line);
        line.frames.push_back(frame);
        self.shared.told.notify_all();
        // (Not for good: a card that is gone makes nothing any more.)
        let long = |line: &mut Line| line.frames.len() > AHEAD;
        let (mut line, _) = self.shared.told.wait_timeout_while(line, Duration::from_millis(100), long).unwrap_or_else(|e| e.into_inner());
        line.failed.take().map_or(Ok(began.elapsed()), Err)
    }

    /// Shows what is in the line at once.
    fn drain(&self) {
        let mut line = lock(&self.shared.line);
        line.hurry = true;
        self.shared.told.notify_all();
        let left = |line: &mut Line| line.showing || !line.frames.is_empty();
        let (mut line, _) = self.shared.told.wait_timeout_while(line, Duration::from_secs(2), left).unwrap_or_else(|e| e.into_inner());
        line.hurry = false;
    }

    /// The pictures have another size or format from here on.
    pub(super) fn change(&self, size: [u32; 2], format: DXGI_FORMAT) -> Result<(), String> {
        self.drain();
        let show = &mut *lock(&self.shared.show);
        show.air.settle(&show.queue)?;
        show.chain.change(&self.device, size, format)
    }
}

impl Drop for Paced {
    fn drop(&mut self) {
        lock(&self.shared.line).over = true;
        self.shared.told.notify_all();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn work(shared: &Shared, device: &ID3D12Device, made: &ID3D12Fence, intel: bool) {
    use windows::Win32::System::Threading::{GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_HIGHEST};
    // SAFETY: the calling thread's own rank.
    let _ = unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST) };
    let mut last: Option<Instant> = None;
    static MOST: super::super::live::Live = super::super::live::Live::new("LARP_PC_BEAT_MS");
    let mut even = larp_core::beat::Beat::with(larp_core::beat::lead());
    let (mut spare, mut gaps) = (Spare::default(), Gaps::new(Instant::now()));
    let mut line = lock(&shared.line);
    loop {
        let Some(frame) = line.frames.pop_front() else {
            line.showing = false;
            shared.told.notify_all();
            if line.over {
                return;
            }
            line = shared.told.wait(line).unwrap_or_else(|e| e.into_inner());
            continue;
        };
        line.showing = true;
        shared.told.notify_all();
        drop(line);
        // SAFETY: a fence of the screen's. (Without an event the call itself waits; of a card that is gone all fences are at their end.)
        let taken = Instant::now();
        let _ = unsafe { if made.GetCompletedValue() < frame.made { made.SetEventOnCompletion(frame.made, Default::default()) } else { Ok(()) } };
        let ready = Instant::now();
        late::part(late::Part::Card, taken);
        if intel {
            // `LARP_PC_BEAT_MS=<20 at most>`: the pictures of uneven frames go on the frames' average beat, held by so much at the most: V7's way. Off: until
            // 12/30/2026 this asked `Frame::both`, which a frame for Intel's library never has, so nobody has seen it here, and the presents' even steps
            // ([`steps::every`]) and the turn of the picture ([`super::super::pace`]) were found smooth without it. It costs what it holds.
            let hurry = {
                let line = lock(&shared.line);
                line.hurry || line.over
            };
            let most = Duration::from_millis(MOST.get().map_or(0, |ms| ms.min(20)));
            if !most.is_zero() && frame.inputs.is_some() && !hurry {
                sleep_until(even.release(ready, most));
                late::part(late::Part::Beat, ready);
            } else {
                even = larp_core::beat::Beat::with(larp_core::beat::lead());
            }
            let shown = lock(&shared.show).by_intel(device, &frame);
            match shown {
                Ok(shown) => {
                    shared.generated.fetch_add(u64::from(shown - 1), Relaxed);
                    gaps.counted.add(Instant::now(), shown, shown - 1);
                }
                Err(why) => lock(&shared.line).failed = Some(why),
            }
            late::seen(frame.input);
            drop(frame);
            line = lock(&shared.line);
            continue;
        }
        for (i, picture) in frame.set.iter().map(|drawn| &drawn.texture).enumerate().skip(usize::from(!frame.both)) {
            let (behind, hurry) = {
                let line = lock(&shared.line);
                // SAFETY: as above.
                let done = unsafe { made.GetCompletedValue() };
                (line.frames.front().is_some_and(|next| next.made <= done), line.hurry || line.over)
            };
            if hurry && i == 0 {
                continue;
            }
            let copied = lock(&shared.show).copy(device, picture);
            let mut at = Instant::now();
            if !hurry {
                let mut then = due(last, at, frame.step, behind);
                if i == 0 {
                    then -= spare.cut(then.saturating_duration_since(at), frame.step);
                }
                sleep_until(then);
                at = Instant::now();
                // (The steps go on from the time it was due, not from a wake that was a little late.)
                if at.saturating_duration_since(then) < Duration::from_millis(2) {
                    at = then;
                }
            }
            let shown = copied.and_then(|()| lock(&shared.show).chain.present());
            if let Err(why) = shown {
                lock(&shared.line).failed = Some(why);
            }
            last = Some(at);
            gaps.one(Instant::now(), i == 0, ready);
        }
        late::seen(frame.input);
        // (Whoever wants the set again finds it free.)
        drop(frame);
        line = lock(&shared.line);
    }
}

pub(super) fn sleep_until(then: Instant) {
    let left = then.saturating_duration_since(Instant::now());
    if left > AWAKE {
        std::thread::sleep(left - AWAKE);
    }
    while Instant::now() < then {
        std::hint::spin_loop();
    }
}

/// When a picture that is ready since `ready` is shown: `step` after the one that was at `last`, or as soon as it is ready. With the next frame's
/// pictures made already (`behind`) the step is shorter, so that being late once does not stay.
fn due(last: Option<Instant>, ready: Instant, step: Duration, behind: bool) -> Instant {
    let step = if behind { step * 9 / 10 } else { step };
    last.map_or(ready, |last| (last + step).max(ready))
}

/// The wait every frame's first picture has had before its time: a long frame moves all the times behind it back, and without this they stayed there,
/// each picture that much later on the screen than it could be.
#[derive(Default)]
struct Spare {
    least: Option<Duration>,
    seen: u32,
}

impl Spare {
    /// The frames that are looked at before a cut.
    const FRAMES: u32 = 8;
    /// What is left of the wait: frames differ by so much, and one that is a little slower is still in time.
    const KEPT: Duration = Duration::from_millis(2);

    /// What to take off this picture's time, `wait` from now: nothing for most, for one in [`Self::FRAMES`] the wait all of them had beyond
    /// [`Self::KEPT`], an eighth of a step at the most.
    fn cut(&mut self, wait: Duration, step: Duration) -> Duration {
        self.least = Some(self.least.map_or(wait, |least| least.min(wait)));
        self.seen += 1;
        if self.seen < Self::FRAMES {
            return Duration::ZERO;
        }
        self.seen = 0;
        self.least.take().unwrap_or_default().saturating_sub(Self::KEPT).min(step / 8)
    }
}

/// The time a frame takes, that the steps are cut from: the middle ones of the last few. One long frame among them moves nothing.
#[derive(Default)]
pub(super) struct Beat {
    last: Option<Instant>,
    took: VecDeque<Duration>,
}

impl Beat {
    const FRAMES: usize = 9;

    /// The engine came with a frame `now`, after it had `waited` for the line of the one before: the step from picture to picture, and whether the
    /// frame has to do with the one before.
    ///
    /// (The wait does not count: with it, long steps made the engine wait, and frames that took so long made long steps. After one of 120 ms the game
    /// ran at half its rate for seconds.)
    pub(super) fn step(&mut self, now: Instant, waited: Duration) -> (Duration, bool) {
        let took = self.last.replace(now).map(|last| now.saturating_duration_since(last));
        let Some(took) = took.filter(|&took| took <= STEPS[1]) else {
            // (Nobody knows how long the next takes: it is shown at once.)
            self.took.clear();
            return (STEPS[0] / 2, false);
        };
        if self.took.len() == Self::FRAMES {
            self.took.pop_front();
        }
        self.took.push_back(took.saturating_sub(waited).max(STEPS[0]));
        let mut sorted: Vec<_> = self.took.iter().copied().collect();
        sorted.sort();
        let out = sorted.len() / 4;
        let middle = &sorted[out..sorted.len() - out];
        (middle.iter().sum::<Duration>() / middle.len() as u32 / 2, true)
    }
}

/// How even the pictures are: the times from one to the next, to a generated one and to the engine's.
struct Gaps {
    counted: Counted,
    said: Instant,
    last: Option<Instant>,
    all: [Vec<f32>; 2],
    /// How long the engine's were kept after the card had made them.
    kept: Vec<f32>,
}

impl Gaps {
    fn new(now: Instant) -> Gaps {
        Gaps { counted: Counted::new(now), said: now, last: None, all: Default::default(), kept: Vec::new() }
    }

    fn one(&mut self, now: Instant, generated: bool, ready: Instant) {
        if !generated {
            self.kept.push(now.saturating_duration_since(ready).as_secs_f32() * 1000.0);
        }
        if let Some(last) = self.last.replace(now) {
            self.all[usize::from(!generated)].push(now.saturating_duration_since(last).as_secs_f32() * 1000.0);
        }
        self.counted.add(now, 1, generated.into());
        if now.saturating_duration_since(self.said) >= SAID {
            self.said = now;
            if let Some(line) = said(&mut self.all, &mut self.kept) {
                tracing::info!("{line}");
            }
            self.all.iter_mut().for_each(Vec::clear);
            self.kept.clear();
        }
    }
}

fn said(all: &mut [Vec<f32>; 2], kept: &mut [f32]) -> Option<String> {
    let counts = [all[0].len(), all[1].len()];
    // The middle one, and the one that one in twenty is longer than.
    let of = |times: &mut [f32]| {
        times.sort_by(f32::total_cmp);
        let at = |part: f32| times.get(((times.len() as f32 * part) as usize).min(times.len().saturating_sub(1))).copied();
        Some([at(0.5)?, at(0.95)?])
    };
    let [generated, engines] = all.each_mut().map(|gaps| of(gaps));
    let ([g, g95], [e, e95], [k, k95]) = (generated?, engines?, of(kept)?);
    Some(format!(
        "frame generation: {} pictures generated between {}; from one picture to the next {g:.1} ms to a generated one ({g95:.1} for one in twenty), {e:.1} ms to the engine's ({e95:.1}); the engine's are shown {k:.1} ms after the card has made them ({k95:.1})",
        counts[0], counts[1]
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    const MS: Duration = Duration::from_millis(1);

    #[test]
    fn pictures_are_a_step_apart_however_unevenly_they_were_ready() {
        let start = Instant::now();
        // A frame each 20 ms, both its pictures ready at once, up to 6 ms late.
        let (mut last, mut gaps) = (None, Vec::new());
        for (n, late) in [6, 0, 5, 2, 6, 1, 0, 4].into_iter().enumerate() {
            let ready = start + MS * (20 * n as u32 + late);
            for _ in 0..2 {
                let at = due(last, ready, MS * 10, false);
                gaps.extend(last.map(|l| at - l));
                last = Some(at);
            }
        }
        assert!(gaps.iter().all(|g| *g == MS * 10), "{gaps:?}");
    }

    #[test]
    fn none_is_shown_before_it_is_ready_and_being_late_is_caught_up() {
        let start = Instant::now();
        assert_eq!(due(None, start, MS * 10, false), start);
        assert_eq!(due(Some(start), start + MS * 30, MS * 10, true), start + MS * 30);
        assert_eq!(due(Some(start), start, MS * 10, true), start + MS * 9);
    }

    #[test]
    fn a_wait_every_frame_has_is_taken_back_and_a_little_is_left() {
        let start = Instant::now();
        // A frame each 28 ms, one of them 20 ms late: its pictures and all behind them wait on.
        let (mut last, mut spare, mut waits) = (None, Spare::default(), Vec::new());
        for n in 0..200u32 {
            let ready = start + MS * (28 * n + if n == 10 { 20 } else { 0 });
            for i in 0..2 {
                let mut at = due(last, ready, MS * 14, false);
                if i == 0 {
                    waits.push(at.saturating_duration_since(ready));
                    at -= spare.cut(at.saturating_duration_since(ready), MS * 14);
                }
                last = Some(at);
            }
        }
        assert!(waits[11] >= MS * 15, "{:?}", waits[11]);
        assert!(waits[180..].iter().all(|w| *w <= MS * 2), "{:?}", &waits[180..]);
    }

    #[test]
    fn the_beat_is_that_of_the_frames_in_the_middle_and_begins_anew_behind_a_pause() {
        let (mut now, mut beat) = (Instant::now(), Beat::default());
        let mut frame = |took: u64, waited: u64| {
            now += Duration::from_micros(took * 1000);
            beat.step(now, Duration::from_micros(waited * 1000))
        };
        assert_eq!(frame(0, 0), (MS * 2, false), "nobody knows how long the first took");
        assert_eq!(frame(24, 0), (MS * 12, true));
        (0..8).for_each(|_| assert_eq!(frame(24, 0), (MS * 12, true)));
        assert_eq!(frame(120, 0), (MS * 12, true), "one that took long moves nothing");
        (0..8).for_each(|_| assert_eq!(frame(24, 0), (MS * 12, true)));
        // From here on they take 40 ms.
        assert!((0..9).any(|_| frame(40, 0) == (MS * 20, true)));
        // The game stood still.
        assert_eq!(frame(1000, 0), (MS * 2, false));
        assert_eq!(frame(20, 0), (MS * 10, true));
    }

    /// The engine waits for the line, and what it takes from there on is what counts: a long step does not keep itself up.
    #[test]
    fn a_beat_that_is_too_slow_does_not_stay() {
        let (mut now, mut beat) = (Instant::now(), Beat::default());
        beat.step(now, Duration::ZERO);
        // Frames of 20 ms after three of 90 (what the switch does), shown no faster than the steps let them.
        let mut steps = Vec::new();
        let mut waited = Duration::ZERO;
        for n in 0..30 {
            let took = if n < 3 { MS * 90 } else { MS * 20 };
            now += took + waited;
            let (step, _) = beat.step(now, waited);
            waited = (step * 2).saturating_sub(took);
            steps.push(step);
        }
        assert!(steps[2] >= MS * 40 && steps[10..].iter().all(|&s| s == MS * 10), "{steps:?}");
    }

    /// With a window nobody sees, whose buffers are the thread's: every picture gets there, before and after another size.
    #[test]
    fn a_window_shows_both_pictures_of_every_frame() {
        use windows::Win32::UI::WindowsAndMessaging::{CreateWindowExW, WINDOW_EX_STYLE, WS_POPUP};
        use windows::core::w;
        let Some(gpu) = super::super::super::testgpu::Gpu::get() else { return };
        // SAFETY: plain creations.
        let (window, fence): (_, ID3D12Fence) = unsafe {
            let window = CreateWindowExW(WINDOW_EX_STYLE(0), w!("STATIC"), w!(""), WS_POPUP, 0, 0, 64, 32, None, None, None, None);
            (window, gpu.device.CreateFence(0, D3D12_FENCE_FLAG_NONE).unwrap())
        };
        let Ok(window) = window else { return };
        let format = DXGI_FORMAT_R8G8B8A8_UNORM;
        let paced = Paced::new(&gpu.device, fence.clone(), window.0 as usize, [64, 32], format, None).unwrap();
        // SAFETY: a plain query.
        let presents = || unsafe { lock(&paced.shared.show).chain.swap.GetLastPresentCount() }.unwrap();
        let mut made = 0;
        let mut frames = |size: [u32; 2], both: bool| {
            let sets = [0; 4].map(|_| Arc::new([0; 2].map(|_| Drawn::new(&gpu.device, size, format).unwrap())));
            for n in 0..10 {
                let set = sets.iter().find(|s| Arc::strong_count(s) == 1).expect("there are never many").clone();
                gpu.run(|list| {
                    for (i, Drawn { texture: picture, view, .. }) in set.iter().enumerate() {
                        // SAFETY: an open list, a picture that outlives it.
                        unsafe {
                            barrier(list, picture, Use::Home, Use::Target);
                            list.ClearRenderTargetView(*view, &[i as f32, 0.5, n as f32 / 10.0, 1.0], None);
                            barrier(list, picture, Use::Target, Use::Home);
                        }
                    }
                });
                made += 1;
                // SAFETY: the queue that made them.
                unsafe { gpu.queue.Signal(&fence, made) }.unwrap();
                paced.give(Frame { set, patches: None, both, made, step: MS * 8, inputs: None, input: None }).unwrap();
                std::thread::sleep(MS * 16);
            }
            std::thread::sleep(MS * 60);
        };
        frames([64, 32], true);
        assert_eq!(presents(), 20);
        paced.change([96, 48], format).unwrap();
        frames([96, 48], true);
        assert_eq!(presents(), 40);
        frames([96, 48], false);
        assert_eq!(presents(), 50, "without a generated one there is one");
        assert!(lock(&paced.shared.line).failed.is_none());
        drop(paced);
        let said = gpu.complaints();
        assert!(said.is_empty(), "{}", said.join(" | "));
    }

    #[test]
    fn the_rate_stays_until_the_next_and_goes_with_who_counts() {
        let start = Instant::now();
        let mut counted = Counted::new(start);
        // Fifty frames a second with one picture between two.
        (1..=50).for_each(|n| counted.add(start + MS * 20 * n, 2, 1));
        assert_eq!(rate(), Some(100.0));
        counted.add(start + MS * 1020, 2, 1);
        assert_eq!(rate(), Some(100.0));
        // Nothing is generated any more: the engine's rate says it all.
        (52..=101).for_each(|n| counted.add(start + MS * 20 * n, 1, 0));
        (102..=152).for_each(|n| counted.add(start + MS * 20 * n, 1, 0));
        assert_eq!(rate(), None);
        (153..=260).for_each(|n| counted.add(start + MS * 20 * n, 2, 1));
        assert!(rate().is_some());
        drop(counted);
        assert_eq!(rate(), None);
    }

    #[test]
    fn the_log_hears_of_generated_pictures_only() {
        assert_eq!(said(&mut [Vec::new(), vec![16.0; 9]], &mut [1.0]), None);
        let line = said(&mut [vec![8.0, 9.0, 8.5], vec![9.0, 8.0, 7.5]], &mut [10.0, 11.0, 12.0]).unwrap();
        assert!(line.contains("3 pictures generated between 3; from one picture to the next 8.5 ms to a generated one (9.0 for one in twenty), 8.0 ms to the engine's"), "{line}");
        assert!(line.ends_with("shown 11.0 ms after the card has made them (12.0)"), "{line}");
    }
}
