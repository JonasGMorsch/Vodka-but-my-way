//! Evens out XeSS frame generation (`LARP_XEFG_SMOOTH_MS=<1..20>`, off when unset or 0).
//!
//! XeFG shows the generated picture as soon as the frame behind it is done, and the title's own picture half a frame
//! later by its timer. The timer is steady; the frames are not (two in a row differ by 5 ms at the median, 13 ms one time
//! in ten), and all of that lands on one of the two pictures. Here the interpolation, and with it the generated picture,
//! is held until the frames' average interval has passed since the last one, by at most the milliseconds given: what
//! a slow frame then needs is taken from the hold. The cost is that delay, some two thirds of the most on average.
//!
//! The hold is a wait of XeFG's compute queue for a fence that a thread of its own signals, so neither the title's thread nor
//! the graphics queue is stopped. Every value asked for is signalled, whatever happens to the frame.

use std::sync::OnceLock;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::HANDLE;
use windows::Win32::Graphics::Direct3D12::*;

/// Frames whose average is the beat.
const FRAMES: usize = 8;
/// A frame this long is a hitch or a pause: the beat starts anew behind it.
const PAUSE: Duration = Duration::from_millis(100);

/// When finished frames are let go.
#[derive(Default)]
struct Beat {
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
fn lead() -> u32 {
    std::env::var("LARP_XEFG_SMOOTH_LEAD").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(0).min(200)
}

impl Beat {
    /// When to let go of a frame done at `done`: never before, nor more than `most` after.
    fn release(&mut self, done: Instant, most: Duration) -> Instant {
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

fn parse(value: Option<&str>) -> Duration {
    Duration::from_millis(value.and_then(|v| v.trim().parse::<u64>().ok()).unwrap_or(0).min(20))
}

struct Holder {
    fence: ID3D12Fence,
    ask: Sender<(ID3D12Fence, u64)>,
}

fn holder(like: &ID3D12Fence) -> Option<&'static Holder> {
    static HOLDER: OnceLock<Option<Holder>> = OnceLock::new();
    HOLDER
        .get_or_init(|| {
            let most = parse(std::env::var("LARP_XEFG_SMOOTH_MS").ok().as_deref());
            if most.is_zero() && !crate::delay::said() {
                return None;
            }
            let mut device: Option<ID3D12Device> = None;
            // SAFETY: a live fence; its device makes another.
            let fence: ID3D12Fence = unsafe {
                like.GetDevice(&mut device).ok()?;
                device?.CreateFence(0, D3D12_FENCE_FLAG_NONE).ok()?
            };
            let (ask, asked) = std::sync::mpsc::channel::<(ID3D12Fence, u64)>();
            let release = fence.clone();
            std::thread::Builder::new()
                .name("larp-xefg-beat".into())
                .spawn(move || {
                    crate::host::frame_thread();
                    // SAFETY: this thread's own pseudo handle. It sleeps but for microseconds a frame.
                    unsafe {
                        use windows_sys::Win32::System::Threading::*;
                        SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST);
                    }
                    let lead = lead();
                    let mut beat = Beat { lead, ..Beat::default() };
                    for (frame, value) in asked {
                        // SAFETY: live fences. Without an event the call returns once the value is reached; a lost
                        // device reaches every value.
                        let reached = unsafe { frame.SetEventOnCompletion(value, HANDLE::default()) }.is_ok();
                        let done = Instant::now();
                        if reached && !most.is_zero() && super::SHOWN_EACH.load(Relaxed) > 1 {
                            let at = beat.release(done, most);
                            std::thread::sleep(at.saturating_duration_since(Instant::now()));
                        } else {
                            beat = Beat { lead, ..Beat::default() };
                        }
                        // SAFETY: as above.
                        if let Err(error) = unsafe { release.Signal(value) } {
                            tracing::warn!(%error, "XeFG: a held frame could not be let go");
                        }
                        crate::delay::let_go(value, done);
                    }
                })
                .ok()?;
            tracing::info!(most_ms = most.as_millis() as u64, lead = lead(), "XeFG: finished frames are let go on a steady beat (LARP_XEFG_SMOOTH_MS)");
            Some(Holder { fence, ask })
        })
        .as_ref()
}

/// Puts `queue` behind the release of the frame whose work ends at `value` of `frame`. Values rise from call to call.
pub(super) fn hold(queue: &ID3D12CommandQueue, frame: &ID3D12Fence, value: u64) {
    let Some(holder) = holder(frame) else { return };
    // Asked first: a wait is queued only for a value that will be signalled.
    if holder.ask.send((frame.clone(), value)).is_ok() {
        // SAFETY: live queue and fence of one device.
        if let Err(error) = unsafe { queue.Wait(&holder.fence, value) } {
            tracing::warn!(%error, "XeFG: a frame could not be held");
        }
    }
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
    fn it_is_off_unless_asked_for_and_bounded() {
        for (value, want) in [(None, 0), (Some("0"), 0), (Some("x"), 0), (Some(" 12 "), 12), (Some("500"), 20)] {
            assert_eq!(parse(value), ms(want));
        }
    }
}
