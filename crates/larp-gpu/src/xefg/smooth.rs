//! Evens out XeSS frame generation (`LARP_XEFG_SMOOTH_MS=<1..20>`, 12 when unset, 0: off).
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

use larp_core::beat::{Beat, lead, most};

struct Holder {
    fence: ID3D12Fence,
    ask: Sender<(ID3D12Fence, u64)>,
}

fn holder(like: &ID3D12Fence) -> Option<&'static Holder> {
    static HOLDER: OnceLock<Option<Holder>> = OnceLock::new();
    HOLDER
        .get_or_init(|| {
            let most = most();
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
                    let mut beat = Beat::with(lead);
                    for (frame, value) in asked {
                        // SAFETY: live fences. Without an event the call returns once the value is reached; a lost
                        // device reaches every value.
                        let reached = unsafe { frame.SetEventOnCompletion(value, HANDLE::default()) }.is_ok();
                        let done = Instant::now();
                        if reached && !most.is_zero() && super::SHOWN_EACH.load(Relaxed) > 1 {
                            let at = beat.release(done, most);
                            std::thread::sleep(at.saturating_duration_since(Instant::now()));
                        } else {
                            beat = Beat::with(lead);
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
