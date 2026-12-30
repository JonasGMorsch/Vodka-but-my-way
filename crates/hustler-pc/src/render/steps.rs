//! The game moves by the time its pictures are seen, not by the time its processor took (`LARP_PC_STEPS=1`; off unless asked for).
//!
//! The engine measures how long ago its last tick began and moves everything by that. A frame waits in line behind its tick, so a picture that takes long is
//! felt by a tick two or three frames later: the picture stands for 75 ms and moves by 33, and a later one stands for 31 ms and moves by 70. A counter of
//! frames shows one long frame there, the eye sees three jerks. It is worst where much is loaded, as behind a jump to another place (measured 12/30/2026 with
//! `LARP_PC_TICKS_FILE`: one frame in twenty moved by a quarter too much or too little).
//!
//! Here the tick gets what its picture will most likely be seen for: the middle one of the last pictures' times. What that differs from the true time is not
//! forgotten but given back over the next frames, by a small part of a step each, so that the game's clock stays with sound and films. After a halt (a menu, a
//! load) the true time counts, as the engine would have it.
//!
//! The engine's own timer does the rest: only the time it read last is set, before it runs, so that the difference is the step.
//!
//! Alen Ladavac's "The Elusive Frame Timing" (GDC 2018) has the reasons.
use std::collections::VecDeque;
use std::sync::atomic::{AtomicI64, AtomicUsize, Ordering::{Acquire, Relaxed}};
use std::sync::{Mutex, PoisonError};

use windows_sys::Win32::System::Performance::{QueryPerformanceCounter, QueryPerformanceFrequency};

use super::live::Live;

static ON: Live = Live::new("LARP_PC_STEPS");

/// The engine's timer as it was, and where it keeps the counter as it read it last.
pub(crate) static TIMER: AtomicUsize = AtomicUsize::new(0);
pub(crate) static LAST: AtomicUsize = AtomicUsize::new(0);

pub(super) fn on() -> bool {
    ON.get().is_some_and(|n| n != 0)
}

/// Pictures whose middle one says how long the next is seen.
const PICTURES: usize = 8;
/// Milliseconds: longer than this and the game stood still, or loads.
const HALT: f64 = 250.0;
/// How much a step may be off its picture to catch up, and how much of what is missing one step takes on.
const BAND: f64 = 0.15;
const PART: f64 = 0.2;
/// Milliseconds the game's clock may be off the true time. Beyond it the true time counts at once: whatever the pictures say, the game never runs slow for long.
const OFF: f64 = 100.0;

#[derive(Default)]
struct Steps {
    /// When the last picture went to the window, and for how long those before it were seen, in milliseconds.
    seen: Option<f64>,
    pictures: VecDeque<f64>,
    /// The true time less what the game was given.
    behind: f64,
}

impl Steps {
    fn picture(&mut self, now: f64) {
        if let Some(before) = self.seen.replace(now) {
            let ms = now - before;
            if ms > HALT {
                self.pictures.clear();
                return;
            }
            self.pictures.push_back(ms);
            if self.pictures.len() > PICTURES {
                self.pictures.pop_front();
            }
        }
    }

    /// The step of the tick that begins `real` milliseconds behind the last.
    fn step(&mut self, real: f64) -> f64 {
        if !(0.0..=HALT).contains(&real) || self.pictures.len() < 3 {
            self.behind = 0.0;
            return real;
        }
        let mut of: Vec<f64> = self.pictures.iter().copied().collect();
        of.sort_by(f64::total_cmp);
        let usual = of[of.len() / 2];
        self.behind += real;
        let step = if (self.behind - usual).abs() > OFF {
            self.behind.max(1.0)
        } else {
            (usual + (self.behind - usual) * PART).clamp(usual * (1.0 - BAND), usual * (1.0 + BAND)).max(1.0)
        };
        self.behind -= step;
        step
    }
}

static STEPS: Mutex<Steps> = Mutex::new(Steps { seen: None, pictures: VecDeque::new(), behind: 0.0 });

/// The counter, and its counts in a millisecond.
fn counter() -> (i64, f64) {
    static A_SECOND: AtomicI64 = AtomicI64::new(0);
    let (mut now, mut a_second) = (0i64, A_SECOND.load(Relaxed));
    // SAFETY: both write one number, and cannot fail on any Windows this runs on.
    unsafe {
        QueryPerformanceCounter(&mut now);
        if a_second == 0 {
            QueryPerformanceFrequency(&mut a_second);
            A_SECOND.store(a_second, Relaxed);
        }
    }
    (now, a_second.max(1) as f64 / 1e3)
}

/// A frame's picture goes to the window now.
pub(super) fn picture() {
    if on() {
        let (now, ms) = counter();
        STEPS.lock().unwrap_or_else(PoisonError::into_inner).picture(now as f64 / ms);
    }
}

/// In place of the engine's timer, on its update thread.
pub(crate) extern "system" fn timer() {
    let last = LAST.load(Acquire) as *mut i64;
    if !last.is_null() && (on() || super::late::noting()) {
        let (now, ms) = counter();
        // SAFETY: a variable of the engine's that only this thread uses, from here into the timer.
        let before = unsafe { last.read_volatile() };
        let real = (now - before) as f64 / ms;
        let step = if on() { STEPS.lock().unwrap_or_else(PoisonError::into_inner).step(real) } else { real };
        if on() && before != 0 && step != real {
            // SAFETY: as above.
            unsafe { last.write_volatile(now - (step * ms) as i64) };
        }
        super::late::note_step(now, step);
    }
    // SAFETY: the function whose place this took.
    let engine: extern "system" fn() = unsafe { std::mem::transmute(TIMER.load(Acquire)) };
    engine();
}


/// The engine's own, and what stands before it: writes down the camera a frame is drawn with. (`camFrame`: three rows at 0, 10h and 20h, the place at 30h.)
pub(crate) static COPIES: AtomicUsize = AtomicUsize::new(0);
/// Where the engine keeps the camera of the frame it draws, in its image and in memory.
pub(crate) const KEPT: usize = 0xA02_CF40;
pub(crate) static KEPT_AT: AtomicUsize = AtomicUsize::new(0);

pub(crate) extern "system" fn camera(to: usize, frame: usize) -> usize {
    // SAFETY: the function whose place this took.
    let engine: extern "system" fn(usize, usize) -> usize = unsafe { std::mem::transmute(COPIES.load(Acquire)) };
    if to == KEPT_AT.load(Acquire) && frame != 0 {
        // SAFETY: the engine's own argument, a structure longer than this, aligned to 16.
        let at = |bytes: usize| unsafe { ((frame + bytes) as *const f32).read_unaligned() };
        super::late::note_camera(counter().0, [0x30, 0x34, 0x38, 0, 4, 8, 0x10, 0x14, 0x18, 0x20, 0x24, 0x28].map(at));
    }
    engine(to, frame)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ticks two frames ahead of their pictures, one long picture: what the ticks are given, what the pictures are seen for.
    fn behind_a_long_one(ours: bool) -> (f64, f64) {
        let mut s = Steps::default();
        let seen: Vec<f64> = (0..80).map(|k| if k == 40 { 75.0 } else { 27.0 }).collect();
        let (mut at, mut most, mut given) = (0.0, 0.0f64, 0.0);
        for k in 0..seen.len() {
            // The tick of picture `k` starts when picture `k - 2` is through: the long one is felt two frames later.
            let real = if k < 3 { 27.0 } else { seen[k - 2] };
            let step = if ours { s.step(real) } else { real };
            given += real - step;
            if k != 40 {
                most = most.max((step / seen[k] - 1.0).abs());
            }
            if k >= 2 {
                at += seen[k - 2];
                s.picture(at);
            }
        }
        (most, given)
    }

    #[test]
    fn a_long_picture_is_not_felt_as_a_jump_later_and_no_time_is_lost() {
        let (most, _) = behind_a_long_one(false);
        assert!(most > 1.5, "the engine's own: a picture of 27 ms moves by 75 ({most})");
        let (most, missing) = behind_a_long_one(true);
        assert!(most <= BAND + 1e-9, "{most}");
        assert!(missing.abs() < 1.0, "{missing} ms were not given back");
    }

    #[test]
    fn another_speed_is_taken_on_and_a_halt_is_the_engines() {
        let mut s = Steps::default();
        let mut at = 0.0;
        let mut run = |s: &mut Steps, ms: f64, n: usize| {
            let mut last = 0.0;
            for _ in 0..n {
                at += ms;
                s.picture(at);
                last = s.step(ms);
            }
            last
        };
        assert!((run(&mut s, 30.0, 40) - 30.0).abs() < 0.01);
        assert!((run(&mut s, 20.0, 60) - 20.0).abs() < 0.01);
        assert!(s.behind.abs() < 0.1, "{}", s.behind);
        // A menu: the true time, and nothing to give back.
        assert_eq!((s.step(4000.0), s.behind), (4000.0, 0.0));
        s.picture(at + 4000.0);
        assert_eq!(s.step(30.0), 30.0, "no pictures to go by yet");
    }

    /// 12/30/2026, the first try in the game: every picture was told of twice, and the game ran a quarter too slow.
    #[test]
    fn pictures_that_say_something_wrong_do_not_slow_the_game_down() {
        for wrong in [0.3, 0.7, 1.5, 3.0] {
            let mut s = Steps::default();
            let (mut at, mut given, mut most) = (0.0, 0.0, 0.0f64);
            for k in 1..=2000 {
                at += 27.0 * wrong;
                s.picture(at);
                given += s.step(27.0);
                most = most.max((27.0 * f64::from(k) - given).abs());
            }
            assert!(most <= OFF + 81.0, "{wrong}: {most} ms off");
        }
    }

    #[test]
    fn uneven_ticks_become_even_steps() {
        let mut s = Steps::default();
        let (mut at, mut most) = (0.0, 0.0f64);
        for k in 0..200 {
            at += 27.0;
            s.picture(at);
            let step = s.step(if k % 2 == 0 { 20.0 } else { 34.0 });
            if k > 20 {
                most = most.max((step - 27.0).abs());
            }
        }
        assert!(most < 1.5, "{most}");
    }
}
