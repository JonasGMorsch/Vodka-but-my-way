//! The game's tick begins late, so that what the pad says is young when the picture is seen (`LARP_PC_LATE=<ms>`; `LARP_DELAY_STATS=1` says how old,
//! into the log and, with `LARP_DELAY_FILE=<file>`, behind what that file has. Both switches can be turned while the game runs).
//!
//! A frame that is ready early waits: for its even step ([`super::pace`]), for the card to be through with the one before, for its place in the line of
//! those to be shown. All that time is as old as its input, for the game reads the pad first thing in its tick. Begun later by what the frame would wait,
//! the tick costs no frame, and the picture is younger by it. Some of the wait has to stay, or an uneven frame comes too late: that is what the switch
//! says, in milliseconds. By how much ticks may be late is found by what the last frames waited ([`Late`]).
//!
//! The way of a frame from its tick to its present is followed as in `larp-gpu/src/delay.rs`, where the older renderer has the same.
use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::{Acquire, Relaxed}};
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::{Duration, Instant};

use windows_sys::Win32::System::Performance::{QueryPerformanceCounter, QueryPerformanceFrequency};

use super::live::Live;

/// Milliseconds of waiting that are left to a frame. Nought, or nothing: ticks begin as they come.
static LEFT: Live = Live::new("LARP_PC_LATE");
static STATS: Live = Live::new("LARP_DELAY_STATS");
/// `LARP_PC_LATE_LINE=1`: what a present waits behind the pictures that are to be shown before it counts as well, and ticks may be late by nearly a whole
/// frame. A game that makes as many pictures as the panel shows never empties that line by itself: each hitch leaves one more in it, and the input was 108,
/// 126, 145 and then for good 165 ms old (12/30/2026, 60 Hz, XeSS 2x, 30 frames a second).
static LINE: Live = Live::new("LARP_PC_LATE_LINE");
/// A present of Intel's takes so long with nothing before it (milliseconds, of the same day).
const PRESENTS: f32 = 8.0;
/// Frames to a line of the log.
const FRAMES: usize = 300;
/// More frames under way than this are of a hand-over that did not come.
const MOST: usize = 8;
/// Between two ticks: the game stood still, or loads.
const APART: Duration = Duration::from_millis(250);

/// How late ticks begin.
#[derive(Default)]
struct Late {
    /// Found slowly; and what the last frame leaves of it.
    found: f32,
    now: f32,
    waits: [f32; Late::FRAMES],
    seen: usize,
}

impl Late {
    const FRAMES: usize = 12;

    /// How late a tick may be, of frames that take `usual`.
    fn most(usual: f32, line: bool) -> f32 {
        if line { usual * 0.9 } else { (usual * 0.6).min(20.0) }
    }

    /// A frame waited `ms` in all, `left` are to stay, and a tick is late by `most` at the most ([`Self::most`]). Slow to grow, for a tick that begins too late costs a frame's time; quick to go
    /// back, at once by half of what a single frame lacks.
    fn waited(&mut self, ms: f32, left: f32, most: f32) {
        self.waits[self.seen % Self::FRAMES] = ms;
        self.seen += 1;
        if self.seen < Self::FRAMES {
            return;
        }
        let mut waits = self.waits;
        waits.sort_by(f32::total_cmp);
        // (One in twelve may be a slow one.)
        let over = waits[1] - left;
        self.found = (self.found + (over * 0.06).clamp(-1.0, 0.25)).clamp(0.0, most);
        self.now = (self.found - (left - ms).max(0.0) * 0.5).max(0.0);
    }
}

#[derive(Default)]
struct Way {
    late: Late,
    /// When the last tick began, and that of the frame each place has: the tick, what it handed over, what the render thread has begun.
    last: Option<Instant>,
    ticking: Option<Instant>,
    built: Option<Instant>,
    posted: VecDeque<Instant>,
    /// Milliseconds from tick to picture, those the ticks were late by, those the frames waited.
    ages: Vec<f32>,
    late_by: f32,
    waited: f32,
    counted: u32,
}

impl Way {
    fn tick(&mut self, now: Instant) {
        if self.last.is_some_and(|last| now.saturating_duration_since(last) > APART) {
            self.late = Late::default();
        }
        (self.last, self.ticking) = (Some(now), Some(now));
    }

    fn posted(&mut self) {
        // (A frame no tick built has no input to be old.)
        let Some(of) = self.built.take() else { return self.posted.clear() };
        self.posted.push_back(of);
        if self.posted.len() > MOST {
            self.posted.pop_front();
        }
    }

    fn aged(&mut self, ms: f32) -> Option<String> {
        self.ages.push(ms);
        if self.ages.len() < FRAMES {
            return None;
        }
        self.ages.sort_by(f32::total_cmp);
        let (n, of) = (self.ages.len(), self.counted.max(1) as f32);
        let line = format!(
            "input is {:.1} ms old when its picture goes to the window (half of {n} frames; one in twenty over {:.1}); ticks began {:.1} ms late, frames waited {:.1} ms",
            self.ages[n / 2],
            self.ages[n * 19 / 20],
            self.late_by / of,
            self.waited / of
        );
        self.ages.clear();
        (self.late_by, self.waited, self.counted) = (0.0, 0.0, 0);
        Some(line)
    }
}

fn way() -> MutexGuard<'static, Way> {
    static WAY: OnceLock<Mutex<Way>> = OnceLock::new();
    WAY.get_or_init(Mutex::default).lock().unwrap_or_else(PoisonError::into_inner)
}

fn left() -> Option<f32> {
    LEFT.get().filter(|&ms| ms != 0).map(|ms| ms as f32)
}

/// Whether frames are followed at all.
fn on() -> bool {
    static FILED: OnceLock<bool> = OnceLock::new();
    left().is_some() || super::steps::on() || STATS.get().is_some_and(|n| n != 0) || *FILED.get_or_init(|| std::env::var_os(FILE).is_some())
}

/// `LARP_PC_TICKS_FILE=<file>`: a line for each frame, when its tick began and when its picture went to the window, in the counts of
/// `QueryPerformanceCounter` (what tools that write down the presents use as well). The game moves everything by the time between ticks, and what is
/// seen moves by the time between pictures: where the two are unlike, movement is uneven though the pictures come evenly.
const FILE: &str = "LARP_PC_TICKS_FILE";

fn to() -> Option<&'static Mutex<std::fs::File>> {
    static TO: OnceLock<Option<Mutex<std::fs::File>>> = OnceLock::new();
    TO.get_or_init(|| std::fs::File::create(std::env::var_os(FILE)?).ok().map(Mutex::new)).as_ref()
}

pub(crate) fn noting() -> bool {
    to().is_some()
}

/// The step the game is given at `now`, in microseconds: a line of its own, `s,<counter>,<step>`.
pub(super) fn note_step(now: i64, ms: f64) {
    use std::io::Write;
    if let Some(to) = to() {
        let _ = writeln!(to.lock().unwrap_or_else(PoisonError::into_inner), "s,{now},{:.0}", ms * 1e3);
    }
}

/// The camera of a frame, where it stands and where it looks: `c,<counter>,<x>,<y>,<z>,<nine numbers of its three rows>`.
pub(super) fn note_camera(now: i64, n: [f32; 12]) {
    use std::io::Write;
    if let Some(to) = to() {
        let words: Vec<String> = n.iter().map(|n| format!("{n:.5}")).collect();
        let _ = writeln!(to.lock().unwrap_or_else(PoisonError::into_inner), "c,{now},{}", words.join(","));
    }
}

fn noted(ago: Duration) {
    use std::io::Write;
    let Some(to) = to() else { return };
    let (mut now, mut a_second) = (0i64, 0i64);
    // SAFETY: both write one number.
    if unsafe { QueryPerformanceCounter(&mut now) != 0 && QueryPerformanceFrequency(&mut a_second) != 0 } {
        let began = now - (ago.as_secs_f64() * a_second as f64) as i64;
        let _ = writeln!(to.lock().unwrap_or_else(PoisonError::into_inner), "{began},{now}");
    }
}

/// The engine's tick as it was.
pub(crate) static TICK: AtomicUsize = AtomicUsize::new(0);

/// In place of the engine's tick, on its update thread, whose first jobs read the pad.
pub(crate) extern "system" fn tick(state: usize) -> usize {
    if on() {
        if left().is_some() {
            // (What AMD's driver takes of the waits below is no wait of the frames any more, and this one goes back by it.)
            let late = way().late.now;
            // (Below that a sleep is longer than what it is for.)
            if late >= 0.5 {
                std::thread::sleep(Duration::from_secs_f32(late / 1e3));
            }
        }
    }
    super::anti_lag::tick();
    if on() {
        way().tick(Instant::now());
    }
    // SAFETY: the function whose place this took; its caller passes the state alone.
    let engine: extern "system" fn(usize) -> usize = unsafe { std::mem::transmute(TICK.load(Acquire)) };
    engine(state)
}

/// The frame heaps turn: the tick has a frame for the render thread. (At their second turn in a tick, nothing.)
pub(super) fn built() {
    if on() {
        let mut way = way();
        if let Some(of) = way.ticking.take() {
            way.built = Some(of);
        }
    }
}

/// The render thread begins the frame with `token`, 0 for a new one.
pub(crate) fn posted(token: u64) {
    if token == 0 && on() {
        way().posted();
    }
}

/// What stands between a frame and its present on the thread that shows them, and how long it did, in microseconds of all frames since the last line:
/// the card, the even beat, Intel's library for latency, the present itself.
#[derive(Clone, Copy)]
pub(super) enum Part {
    Card,
    Beat,
    Xell,
    Present,
}

static PARTS: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];

pub(super) fn part(which: Part, since: Instant) {
    PARTS[which as usize].fetch_add(since.elapsed().as_micros() as u64, Relaxed);
}

/// A line for the log goes behind what `LARP_DELAY_FILE` has as well, with the seconds of the run: a run at play logs warnings only.
fn filed(line: &str) {
    use std::io::Write;
    static TO: OnceLock<Option<(Mutex<std::fs::File>, Instant)>> = OnceLock::new();
    let to = TO.get_or_init(|| {
        let file = std::env::var_os("LARP_DELAY_FILE")?;
        Some((Mutex::new(std::fs::OpenOptions::new().create(true).append(true).open(file).ok()?), Instant::now()))
    });
    if let Some((to, began)) = to {
        let _ = writeln!(to.lock().unwrap_or_else(PoisonError::into_inner), "{:.0} s: {line}", began.elapsed().as_secs_f32());
    }
}

/// Microseconds the frame that is shown next has waited so far.
static WAITED: AtomicU64 = AtomicU64::new(0);

/// Microseconds the last present stood behind others ([`LINE`]).
static HELD: AtomicU64 = AtomicU64::new(0);

/// A present of Intel's took so long.
pub(super) fn presented(time: Duration) {
    HELD.store((time.as_secs_f32() * 1e6 - PRESENTS * 1e3).max(0.0) as u64, Relaxed);
}

/// The thread that shows pictures had to wait.
pub(super) fn waited(time: Duration) {
    WAITED.fetch_add(time.as_micros() as u64, Relaxed);
}

/// That thread is about to show a frame, and is through with its waits. When the frame's tick began.
pub(super) fn shows() -> Option<Instant> {
    let ms = WAITED.swap(0, Relaxed) as f32 / 1e3;
    if !on() {
        return None;
    }
    let mut way = way();
    let of = way.posted.pop_front()?;
    match left() {
        Some(left) => {
            let line = LINE.get() == Some(1);
            let held = if line { HELD.load(Relaxed) as f32 / 1e3 } else { 0.0 };
            way.late.waited(ms + held, left, Late::most(super::frames::usual().as_secs_f32() * 1e3, line));
        }
        None => way.late = Late::default(),
    }
    let late = way.late.now;
    (way.late_by, way.waited, way.counted) = (way.late_by + late, way.waited + ms, way.counted + 1);
    Some(of)
}

/// The picture of the frame whose tick began `of` is made, and goes to the window.
pub(super) fn seen(of: Option<Instant>) {
    // (Asked for every frame twice where a thread of its own shows the pictures: the first time there is none.)
    let Some(of) = of else { return };
    super::steps::picture();
    noted(of.elapsed());
    if let Some(line) = way().aged(of.elapsed().as_secs_f32() * 1e3) {
        let [card, beat, xell, present] = [0, 1, 2, 3].map(|i| PARTS[i].swap(0, Relaxed) as f64 / 1e3 / FRAMES as f64);
        let line = format!("{line}; on the way to the window: card {card:.1}, even beat {beat:.1}, XeLL {xell:.1}, present {present:.1} ms");
        filed(&line);
        tracing::info!("PC renderer: {line}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_has_the_tick_it_came_from() {
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        let mut way = Way::default();
        let built = |way: &mut Way| way.built = way.ticking.take().or(way.built);
        way.tick(at(0));
        built(&mut way);
        // The next tick begins before this frame is drawn; the heaps turn twice in it.
        way.tick(at(11));
        way.posted();
        built(&mut way);
        built(&mut way);
        way.posted();
        assert_eq!(way.posted, [at(0), at(11)]);
        // A frame without a tick: whatever was under way is not known any more.
        way.posted();
        assert!(way.posted.is_empty());
    }

    /// Milliseconds: the game's update and building, the render thread, the card, and how uneven they are.
    struct Load {
        update: f64,
        builds: f64,
        render: f64,
        card: f64,
        uneven: f64,
    }

    /// The engine's way from tick to picture, `n` frames: how long one takes, and how old its input is in the middle.
    fn played(load: &Load, step: f64, left: Option<f32>, n: usize) -> (f64, f64) {
        let mut seed = 0x2545_F491_4F6C_DD1Du64;
        let mut about = |ms: f64| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            ms * (1.0 + load.uneven * ((seed >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0))
        };
        let mut late = Late::default();
        let (mut ticked, mut rendered, mut presented, mut carded, mut began) = (0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64);
        let (mut ages, mut from) = (Vec::new(), 0.0);
        for i in 0..n {
            let tick = ticked + f64::from(late.now);
            // (It builds when the render thread is through with the frame before.)
            ticked = (tick + about(load.update)).max(rendered) + about(load.builds);
            // (The lists go out while they are written, behind the present of the frame before.)
            let sends = ticked.max(began);
            rendered = sends + about(load.render);
            let first = (sends + 2.0).max(presented);
            began = first;
            let sent = rendered.max(presented) + 1.0;
            let shows = sent.max(carded).max(presented + step);
            let was = carded;
            carded = (first.max(was) + about(load.card)).max(sent + 1.0);
            presented = shows;
            if let Some(left) = left {
                late.waited((shows - sent) as f32, left, Late::most(33.0, false));
            }
            if i == n / 4 {
                from = carded;
            }
            if i > n / 4 {
                ages.push(carded - tick);
            }
        }
        ages.sort_by(f64::total_cmp);
        ((carded - from) / ages.len() as f64, ages[ages.len() / 2])
    }

    #[test]
    fn pictures_get_younger_and_no_fewer() {
        let card = Load { update: 12.0, builds: 4.0, render: 13.0, card: 29.0, uneven: 0.12 };
        for (what, load, step, less) in [
            ("the card is the limit", &card, 0.0, 6.0),
            ("held to even steps", &card, 33.3, 6.0),
            ("the render thread is", &Load { card: 16.0, render: 25.0, ..card }, 0.0, -0.5),
            ("the tick is", &Load { card: 16.0, update: 27.0, ..card }, 0.0, -0.5),
        ] {
            let (took, age) = played(load, step, None, 6000);
            let (late_took, late_age) = played(load, step, Some(4.0), 6000);
            println!("{what}: a frame {took:.2} -> {late_took:.2} ms, its input {age:.1} -> {late_age:.1} ms old");
            assert!(late_took < took * 1.005, "{what}: frames take {late_took:.2} ms, not {took:.2}");
            assert!(age - late_age > less, "{what}: {age:.1} -> {late_age:.1} ms");
        }
    }

    /// Two pictures of each frame on a panel of 60, three of them in line at the most, `slow` frames of a hitch: how long a frame takes and how old its
    /// input is when it is seen, both in the middle of the last half.
    fn on_a_panel(left: Option<(f32, bool)>, card: f64, n: usize) -> (f64, f64) {
        const REFRESH: f64 = 1000.0 / 60.0;
        let mut late = Late::default();
        let (mut free, mut rendered, mut carded, mut shows) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
        // When the thread that presents took the frame before, when it was through with it, and the pictures' times.
        let (mut took, mut through, mut held) = (0.0f64, 0.0f64, 0.0f64);
        let mut line = VecDeque::from([0.0f64; 3]);
        let (mut ages, mut times, mut seed) = (Vec::new(), Vec::new(), 0x2545_F491_4F6C_DD1Du64);
        for i in 0..n {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            let about = 1.0 + 0.1 * ((seed >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0);
            let hitch = if i % 400 == 200 { 60.0 } else { 0.0 };
            let tick = free + f64::from(late.now);
            let built = tick + 12.0 * about + hitch;
            let begins = built.max(rendered);
            free = begins;
            let sent = begins + 12.0 * about;
            // (One frame may wait behind the one that is presented.)
            rendered = sent.max(took);
            let waited = rendered - sent;
            carded = carded.max(sent) + card * about;
            took = rendered.max(through);
            let mut now = took.max(carded);
            let began = now;
            for _ in 0..2 {
                now = now.max(line.pop_front().unwrap());
                shows = ((now / REFRESH).floor() + 1.0).mul_add(REFRESH, 0.0).max(shows + REFRESH);
                line.push_back(shows);
            }
            through = now;
            if let Some((left, whole)) = left {
                late.waited((waited + if whole { held } else { 0.0 }) as f32, left, Late::most(33.3, whole));
            }
            held = now - began;
            if i > n / 2 {
                ages.push(shows - tick);
                times.push(shows);
            }
        }
        ages.sort_by(f64::total_cmp);
        ((times[times.len() - 1] - times[0]) / (times.len() - 1) as f64, ages[ages.len() / 2])
    }

    #[test]
    fn a_line_to_the_panel_is_emptied_and_no_frame_is_lost() {
        let [(took, age), (half_took, half), (whole_took, whole)] = [None, Some((6.0, false)), Some((6.0, true))].map(|left| on_a_panel(left, 25.0, 6000));
        println!("card to spare: as it is {took:.2} ms, {age:.1} old; late {half_took:.2}, {half:.1}; with the line {whole_took:.2}, {whole:.1}");
        assert!(half < age - 10.0 && whole < half - 10.0, "{age:.1} {half:.1} {whole:.1}");
        assert!(half_took < took * 1.005 && whole_took < took * 1.005, "{took:.2} {half_took:.2} {whole_took:.2}");
        // The card is the limit: nothing of the panel's to empty, and no slower.
        let [(took, age), (whole_took, whole)] = [None, Some((6.0, true))].map(|left| on_a_panel(left, 38.0, 6000));
        println!("the card is the limit: {took:.2} ms, {age:.1} old; with the line {whole_took:.2}, {whole:.1}");
        assert!(whole_took < took * 1.01 && whole < age + 1.0, "{took:.2} {whole_took:.2}, {age:.1} {whole:.1}");
    }

    #[test]
    fn after_a_pause_ticks_begin_as_they_come() {
        let start = Instant::now();
        let mut way = Way::default();
        way.tick(start);
        (0..200).for_each(|_| way.late.waited(15.0, 4.0, Late::most(33.0, false)));
        assert!(way.late.now > 10.0);
        // One slow frame takes half of what it lacks at once.
        let was = way.late.now;
        way.late.waited(0.0, 4.0, Late::most(33.0, false));
        assert!(way.late.now < was - 1.7);
        way.tick(start + Duration::from_secs(1));
        assert_eq!(way.late.now, 0.0);
    }
}
