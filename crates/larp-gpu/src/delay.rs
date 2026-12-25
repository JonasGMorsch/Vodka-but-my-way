//! How old a frame is when it is shown (`LARP_DELAY_STATS=1`), from the start of the game tick that read its input, and
//! where that time went: the tick, the render thread, the submit thread, the card, the hold of [`crate::xefg`]'s beat.
//! The frames go by the places where the title hands them on, as [`crate::reflex`]'s numbers do, whose calls these
//! stand beside; no driver is asked anything.
//!
//! `LARP_TICK_LATE_US` starts each tick that much later. A frame that waits for the submit thread to be done with the one
//! before has read its input too early by that wait; begun later it costs no frame, and what is shown is younger. With
//! `auto` the ticks are late by as much as leaves a short wait ([`Late`]), up to [`Late::MOST`].

use std::collections::VecDeque;
use larp_core::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::{Duration, Instant};

/// Frames to a line of the log.
const FRAMES: usize = 300;
/// More frames under way than this are of a hand-over that did not come.
const MOST: usize = 8;

/// When a frame passed each place: its tick's start, the tick's hand-over, the render thread's start, the submit
/// thread's start, its present.
#[derive(Clone, Copy)]
struct Frame {
    at: [Instant; PLACES],
}
const PLACES: usize = 5;
/// What lies between the places, then the card behind the present, the hold, and all of it.
const STAGES: [&str; 7] = ["tick", "for the render thread", "for the submit thread", "submit", "card", "held", "all"];

/// How late ticks may start, by how long the last frames waited for the submit thread.
#[derive(Default)]
struct Late {
    ms: f32,
    waits: [f32; Late::FRAMES],
    seen: usize,
}

impl Late {
    const FRAMES: usize = 16;
    /// The wait left to the quicker frames, in ms: three in four wait longer.
    const LEFT: f32 = 1.0;
    const MOST: f32 = 8.0;

    /// A frame waited `ms`. Slow to grow, for a tick begun too late costs a frame's time, and quick to go back.
    fn waited(&mut self, ms: f32) {
        self.waits[self.seen % Self::FRAMES] = ms;
        self.seen += 1;
        if self.seen < Self::FRAMES {
            return;
        }
        let mut waits = self.waits;
        waits.sort_by(f32::total_cmp);
        let over = waits[Self::FRAMES / 4] - Self::LEFT;
        self.ms = (self.ms + (over * 0.1).clamp(-0.4, 0.15)).clamp(0.0, Self::MOST);
    }
}

#[derive(Default)]
struct Way {
    late: Late,
    ticking: Option<Frame>,
    built: Option<Frame>,
    posted: VecDeque<Frame>,
    submitting: Option<Frame>,
    /// Presented frames by the fence value their work ends at.
    sent: VecDeque<(u64, Frame)>,
    seen: Vec<[f32; STAGES.len()]>,
}

impl Way {
    fn tick(&mut self, now: Instant) {
        self.ticking = Some(Frame { at: [now; PLACES] });
    }

    fn built(&mut self, now: Instant) {
        if let Some(mut frame) = self.ticking.take() {
            frame.at[1] = now;
            self.built = Some(frame);
        }
    }

    fn posted(&mut self, now: Instant) {
        // (A frame no tick built has no input to be old.)
        let Some(mut frame) = self.built.take() else { return self.posted.clear() };
        frame.at[2] = now;
        self.posted.push_back(frame);
        if self.posted.len() > MOST {
            self.posted.pop_front();
        }
    }

    fn submitting(&mut self, now: Instant) {
        self.submitting = self.posted.pop_front().map(|mut frame| {
            frame.at[3] = now;
            self.late.waited(now.saturating_duration_since(frame.at[2]).as_secs_f32() * 1e3);
            frame
        });
    }

    fn sent(&mut self, value: u64, now: Instant) {
        if let Some(mut frame) = self.submitting.take() {
            frame.at[4] = now;
            self.sent.push_back((value, frame));
            if self.sent.len() > MOST {
                self.sent.pop_front();
            }
        }
    }

    fn let_go(&mut self, value: u64, done: Instant, gone: Instant) -> bool {
        while let Some(&(of, frame)) = self.sent.front() {
            if of > value {
                break;
            }
            self.sent.pop_front();
            if of == value {
                let ms = |a: Instant, b: Instant| b.saturating_duration_since(a).as_secs_f32() * 1e3;
                let p = frame.at;
                self.seen.push([
                    ms(p[0], p[1]), ms(p[1], p[2]), ms(p[2], p[3]), ms(p[3], p[4]), ms(p[4], done), ms(done, gone), ms(p[0], gone),
                ]);
            }
        }
        self.seen.len() >= FRAMES
    }

    fn line(&mut self) -> String {
        use std::fmt::Write;
        let n = self.seen.len().max(1) as f32;
        let mut line = String::new();
        for (i, name) in STAGES.iter().enumerate() {
            let _ = write!(line, "{name} {:.1} ms, ", self.seen.iter().map(|s| s[i]).sum::<f32>() / n);
        }
        let mut all: Vec<f32> = self.seen.iter().map(|s| s[STAGES.len() - 1]).collect();
        all.sort_by(f32::total_cmp);
        let _ = write!(line, "one in twenty over {:.1} ms", all.get(all.len() * 19 / 20).copied().unwrap_or(0.0));
        self.seen.clear();
        line
    }
}

/// Whether the delay is said in the log.
pub(crate) fn said() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("LARP_DELAY_STATS").is_ok_and(|v| v.trim() == "1"))
}

enum Ticks {
    AsTheyCome,
    LateBy(Duration),
    Auto,
}

fn ticks() -> &'static Ticks {
    static TICKS: OnceLock<Ticks> = OnceLock::new();
    TICKS.get_or_init(|| {
        let asked = std::env::var("LARP_TICK_LATE_US").unwrap_or_default();
        let ticks = match asked.trim() {
            "auto" => Ticks::Auto,
            us => match us.parse::<u64>().unwrap_or(0).min(20_000) {
                0 => return Ticks::AsTheyCome,
                us => Ticks::LateBy(Duration::from_micros(us)),
            },
        };
        tracing::info!(asked, "game ticks start later (LARP_TICK_LATE_US)");
        ticks
    })
}

/// Whether frames are followed from tick to present at all.
fn on() -> bool {
    said() || matches!(ticks(), Ticks::Auto)
}

fn way() -> MutexGuard<'static, Way> {
    static WAY: OnceLock<Mutex<Way>> = OnceLock::new();
    WAY.get_or_init(Mutex::default).lock().unwrap_or_else(PoisonError::into_inner)
}

/// The update thread is about to run a game tick.
pub(crate) fn tick() {
    let late = match ticks() {
        Ticks::AsTheyCome => Duration::ZERO,
        Ticks::LateBy(late) => *late,
        Ticks::Auto => Duration::from_secs_f32(way().late.ms / 1e3),
    };
    if !late.is_zero() {
        std::thread::sleep(late);
    }
    if on() {
        way().tick(Instant::now());
    }
}

/// The tick hands its frame to the render thread.
pub(crate) fn built() {
    if on() {
        way().built(Instant::now());
    }
}

/// The render thread begins the frame with `token`, 0 for a new one.
pub(crate) fn posted(token: u64) {
    if token == 0 && on() {
        way().posted(Instant::now());
    }
}

/// The submit thread begins a frame.
pub(crate) fn submitting() {
    if on() {
        way().submitting(Instant::now());
    }
}

/// The frame is presented; its work on the card ends at `value`.
pub(crate) fn sent(value: u64) {
    if on() {
        way().sent(value, Instant::now());
    }
}

/// The card was done with the frame at `done`, and it was let go now. Its generated picture is shown then, its own half a
/// frame later.
pub(crate) fn let_go(value: u64, done: Instant) {
    if said() {
        let mut way = way();
        if way.let_go(value, done, Instant::now()) {
            let (line, late) = (way.line(), way.late.ms);
            drop(way);
            let late = if matches!(ticks(), Ticks::Auto) { format!("; ticks now start {late:.1} ms later") } else { String::new() };
            tracing::info!("delay of {FRAMES} frames from their tick's start until let go: {line}{late}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_frame_keeps_its_ticks_start_through_every_hand_over() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let mut way = Way::default();
        way.tick(at(0));
        way.built(at(10));
        // The next tick begins before this frame is drawn.
        way.tick(at(11));
        way.posted(at(12));
        way.submitting(at(15));
        way.built(at(20));
        way.sent(7, at(25));
        way.posted(at(26));
        way.submitting(at(27));
        way.sent(8, at(40));
        assert!(!way.let_go(7, at(30), at(34)));
        way.let_go(8, at(45), at(46));
        assert_eq!(way.seen, [[10.0, 2.0, 3.0, 10.0, 5.0, 4.0, 34.0], [9.0, 6.0, 1.0, 13.0, 5.0, 1.0, 35.0]]);
        assert!(way.line().starts_with("tick 9.5 ms, for the render thread 4.0 ms"));
        assert!(way.seen.is_empty());
    }

    #[test]
    fn ticks_go_later_only_while_frames_wait_and_come_back_quicker() {
        // Every ms a tick is late is one the frame waits less.
        let run = |late: &mut Late, wait: f32, frames: usize| {
            for k in 0..frames {
                let ms = (wait + [-0.8, 0.0, 0.5, 1.5][k % 4] - late.ms).max(0.0);
                late.waited(ms);
            }
        };
        let mut late = Late::default();
        run(&mut late, 0.5, 200);
        assert_eq!(late.ms, 0.0);
        run(&mut late, 5.0, 400);
        assert!((3.0..=4.5).contains(&late.ms), "{}", late.ms);
        run(&mut late, 0.5, 40);
        assert!(late.ms < 1.5, "{}", late.ms);
        run(&mut late, 50.0, 2000);
        assert_eq!(late.ms, Late::MOST);
    }

    #[test]
    fn frames_without_a_tick_and_lost_ones_leave_no_wrong_age() {
        let now = Instant::now();
        let mut way = Way::default();
        way.posted(now);
        way.submitting(now);
        way.sent(1, now);
        way.let_go(1, now, now);
        assert!(way.seen.is_empty());
        for value in 2..30 {
            way.tick(now);
            way.built(now);
            way.posted(now);
            way.submitting(now);
            way.sent(value, now);
        }
        assert_eq!(way.sent.len(), MOST);
        way.let_go(29, now, now);
        assert!(way.sent.is_empty() && way.seen.len() == 1);
    }
}
