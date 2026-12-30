//! The steady beat finished frames are let go on before a frame generator shows them: V7's own way of showing (`larp-gpu`, `xefg::smooth`) and the
//! direct renderer's (`hustler-pc`) keep the same.
use std::time::{Duration, Instant};

/// Frames whose average is the beat.
const FRAMES: usize = 8;
/// A frame this long is a hitch or a pause: the beat starts anew behind it.
const PAUSE: Duration = Duration::from_millis(100);

/// When finished frames are let go.
#[derive(Default)]
pub struct Beat {
    /// When the last frame was done, and when it was let go.
    last: Option<(Instant, Instant)>,
    /// The last frames' lengths, the oldest overwritten first.
    lengths: [Duration; FRAMES],
    seen: usize,
    /// What the beat is quicker than the frames, in thousandths ([`lead`]).
    lead: u32,
}

/// `LARP_XEFG_SMOOTH_LEAD`, in thousandths of the beat, 0 unless set. On a beat of the frames' average a hold
/// taken behind a quick frame goes back as that frame leaves the average; on a quicker beat it goes back sooner.
pub fn lead() -> u32 {
    std::env::var("LARP_XEFG_SMOOTH_LEAD").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(0).min(200)
}

impl Beat {
    /// One that is `lead` thousandths quicker than the frames ([`lead`]).
    pub fn with(lead: u32) -> Self {
        Self { lead, ..Self::default() }
    }

    /// When to let go of a frame done at `done`: never before, nor more than `most` after.
    pub fn release(&mut self, done: Instant, most: Duration) -> Instant {
        let Some((before, released)) = self.last else {
            self.last = Some((done, done));
            return done;
        };
        let length = done.saturating_duration_since(before);
        if length > PAUSE {
            *self = Self { last: Some((done, done)), lead: self.lead, ..Self::default() };
            return done;
        }
        self.lengths[self.seen % FRAMES] = length;
        self.seen += 1;
        let n = self.seen.min(FRAMES);
        let beat = self.lengths[..n].iter().sum::<Duration>() / n as u32 * (1000 - self.lead) / 1000;
        let at = (released + beat).clamp(done, done + most);
        self.last = Some((done, at));
        at
    }
}

/// The most a frame is held (`LARP_XEFG_SMOOTH_MS`, 20 at most, 0: never). Only XeSS frame generation asks.
pub fn most() -> Duration {
    parse(std::env::var("LARP_XEFG_SMOOTH_MS").ok().as_deref())
}

/// (12: pictures within 2 ms of even 60% -> 89% of the time, 12/23/2026, for some 8 ms on average.)
const USUAL_MS: u64 = 12;

fn parse(value: Option<&str>) -> Duration {
    Duration::from_millis(value.and_then(|v| v.trim().parse::<u64>().ok()).unwrap_or(USUAL_MS).min(20))
}

#[cfg(test)]
mod tests {
    use super::*;

    const MOST: Duration = Duration::from_millis(12);
    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    #[test]
    fn uneven_frames_are_let_go_evenly_and_never_early_or_past_the_most() {
        let (mut beat, mut done) = (Beat::default(), Instant::now());
        let mut released = Vec::new();
        for k in 0..40 {
            done += ms(if k % 2 == 0 { 24 } else { 32 });
            let at = beat.release(done, MOST);
            assert!(at >= done && at <= done + MOST);
            released.push(at);
        }
        for pair in released[20..].windows(2) {
            let gap = pair[1] - pair[0];
            assert!(gap > ms(27) && gap < ms(29), "{gap:?}");
        }
    }

    #[test]
    fn with_a_lead_the_hold_behind_a_quick_frame_goes_back_sooner() {
        let held = |lead: u32| {
            let (mut beat, mut done) = (Beat { lead, ..Beat::default() }, Instant::now());
            for n in [30, 30, 30, 30, 22, 30, 30, 30] {
                done += ms(n);
                beat.release(done, MOST);
            }
            beat.last.unwrap().1 - done
        };
        assert!(held(0) > ms(1) && held(40) < ms(1), "{:?} {:?}", held(0), held(40));
    }

    #[test]
    fn a_pause_starts_the_beat_anew_without_a_hold() {
        let (mut beat, mut done) = (Beat::default(), Instant::now());
        for _ in 0..10 {
            done += ms(20);
            beat.release(done, MOST);
        }
        done += ms(400);
        assert_eq!(beat.release(done, MOST), done);
        // Quicker frames than the beat are held, but for the most only.
        done += ms(30);
        beat.release(done, MOST);
        done += ms(2);
        assert_eq!(beat.release(done, MOST), done + MOST);
    }

    #[test]
    fn it_is_on_unless_told_otherwise_and_bounded() {
        for (value, want) in [(None, 12), (Some("0"), 0), (Some("x"), 12), (Some(" 5 "), 5), (Some("500"), 20)] {
            assert_eq!(parse(value), ms(want));
        }
    }
}
