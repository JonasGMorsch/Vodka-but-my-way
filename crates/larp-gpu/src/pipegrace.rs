//! `LARP_PIPELINE_GRACE_MS` (default 3000, `0` off): a draw of the world whose
//! graphics pipeline is still being made stays out of the picture until a worker
//! has made it, instead of holding the frame for the driver's compile.
//!
//! Adapted from larp-more-better's `viking_drop.rs` (GPL-3.0).
//!
//! Depth-tested geometry is already left out like that
//! (`Pending::is_async_geometry`). Every other draw was made on the title's own
//! thread at its first use, 60 to 216 ms in the runs this was written for. Now
//! all threads together wait at most `LARP_PIPELINE_WAIT_MS` (default 1) of a
//! frame. Compute, bake draws and the culling chain never lose work and still
//! wait in full, and so does everything while the title is held at its start.
//!
//! The grace of one pipeline ends once its draw was left out in [`FRAMES`]
//! frames and for the whole time, or after [`CEILING`] times that time. The next
//! draw then waits as before, so that none stays out for good.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

/// Pipelines remembered at once; past it all of them begin again.
const MOST: usize = 4096;
const GRACE_MS: u64 = 3000;
const BUDGET_MS: u64 = 1;
const FRAMES: u32 = 8;
const CEILING: u32 = 10;

fn ms(raw: Option<&str>, default: u64) -> Option<Duration> {
    let ms = raw.and_then(|v| v.trim().parse().ok()).unwrap_or(default);
    (ms > 0).then(|| Duration::from_millis(ms))
}

fn settings(grace: Option<&str>, budget: Option<&str>) -> Option<(Duration, Duration)> {
    Some((ms(grace, GRACE_MS)?, ms(budget, BUDGET_MS)?))
}

/// The grace and a frame's budget; `None` when either is switched off.
fn on() -> Option<(Duration, Duration)> {
    static ON: OnceLock<Option<(Duration, Duration)>> = OnceLock::new();
    *ON.get_or_init(|| {
        let [grace, budget] = ["LARP_PIPELINE_GRACE_MS", "LARP_PIPELINE_WAIT_MS"].map(|k| std::env::var(k).ok());
        let on = settings(grace.as_deref(), budget.as_deref());
        tracing::info!(
            grace_ms = on.map_or(0, |(g, _)| g.as_millis() as u64),
            budget_ms = on.map_or(0, |(_, b)| b.as_millis() as u64),
            "pipelines: a world draw whose pipeline is being made stays out until it is made (LARP_PIPELINE_GRACE_MS)"
        );
        on
    })
}

/// What a frame may wait for such draws, all threads together.
pub(crate) fn budget() -> Option<Duration> {
    on().map(|(_, budget)| budget)
}

/// What is known of one pipeline whose draws were left out.
struct Lost {
    first: Instant,
    frame: u64,
    frames: u32,
}

impl Lost {
    fn note(&mut self, frame: u64) {
        if frame != self.frame {
            self.frame = frame;
            self.frames = self.frames.saturating_add(1);
        }
    }

    fn used_up(&self, now: Instant, grace: Duration) -> bool {
        let passed = now.saturating_duration_since(self.first);
        (passed >= grace && self.frames >= FRAMES) || passed >= grace.saturating_mul(CEILING)
    }
}

/// The pipeline known by `key` has just lost a draw of `frame`. Whether its
/// grace is over and its next draw has to wait.
pub(crate) fn over(key: usize, frame: u64) -> bool {
    static LOST: Mutex<Option<HashMap<usize, Lost>>> = Mutex::new(None);
    let Some((grace, _)) = on() else { return true };
    let now = Instant::now();
    let mut lost = LOST.lock().unwrap_or_else(|e| e.into_inner());
    let lost = lost.get_or_insert_with(HashMap::new);
    if lost.len() >= MOST && !lost.contains_key(&key) {
        lost.clear();
    }
    let this = lost.entry(key).or_insert(Lost { first: now, frame, frames: 1 });
    this.note(frame);
    let over = this.used_up(now, grace);
    if over {
        lost.remove(&key);
    }
    over
}

#[cfg(test)]
mod tests {
    use super::*;

    const GRACE: Duration = Duration::from_millis(GRACE_MS);

    #[test]
    fn it_is_on_unless_one_of_its_settings_is_zero() {
        let default = Some((GRACE, Duration::from_millis(BUDGET_MS)));
        assert_eq!(settings(None, None), default);
        assert_eq!(settings(Some(""), Some("on")), default);
        assert_eq!(settings(Some(" 0 "), None), None);
        assert_eq!(settings(None, Some("0")), None);
        assert_eq!(settings(Some("1500"), Some("4")), Some((Duration::from_millis(1500), Duration::from_millis(4))));
    }

    #[test]
    fn the_grace_needs_its_time_and_its_frames_or_the_ceiling() {
        let first = Instant::now();
        let used_up = |frames, passed| Lost { first, frame: 0, frames }.used_up(first + Duration::from_millis(passed), GRACE);
        assert!(!used_up(FRAMES, 2999));
        assert!(used_up(FRAMES, 3000));
        assert!(!used_up(FRAMES - 1, 29_999));
        assert!(used_up(1, 30_000));
    }

    #[test]
    fn a_frame_counts_once_however_many_draws_it_loses() {
        let mut lost = Lost { first: Instant::now(), frame: 10, frames: 1 };
        for frame in [10, 10, 11, 11, 13] {
            lost.note(frame);
        }
        assert_eq!(lost.frames, 3);
    }
}
