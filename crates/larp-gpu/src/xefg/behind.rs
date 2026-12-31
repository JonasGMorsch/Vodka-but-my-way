//! XeFG's present call on a thread of its own (where its queue is its own; `LARP_XEFG_PRESENT_THREAD=0`: not so).
//!
//! Intel's swap chain keeps the thread that calls Present until the title's picture of the frame before has gone out by its
//! timer: 8.5 ms a frame on average, 18 ms at the 95th percentile, in which that thread sends nothing of the next
//! frame. Here the call is made behind it. One call is under way at most, and whoever touches the swap chain next waits for it
//! first ([`join`]): the order of the calls stays, and so does the order on the queues, as the waits between the graphics
//! queue and XeFG's own are queued before the call is handed over.

use std::sync::mpsc::Sender;
use larp_core::sync::{Condvar, Mutex, OnceLock};
use std::time::{Duration, Instant};

type Job = Box<dyn FnOnce() + Send>;

/// One worker, one job at a time.
struct Behind {
    ask: Option<Sender<Job>>,
}

/// Whether a job is under way.
static BUSY: Mutex<bool> = Mutex::new(false);
static IDLE: Condvar = Condvar::new();

/// Says the job is over, however it ended.
struct Over;

impl Drop for Over {
    fn drop(&mut self) {
        *BUSY.lock().unwrap_or_else(|e| e.into_inner()) = false;
        IDLE.notify_all();
    }
}

pub(crate) fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let asked = std::env::var("LARP_XEFG_PRESENT_THREAD").map_or(true, |v| v.trim() != "0");
        if asked {
            tracing::info!("XeFG: presents on a thread of their own (LARP_XEFG_PRESENT_THREAD=0: not so)");
        }
        asked
    }) && super::compute_path().is_some_and(|path| path.own)
}

fn behind() -> &'static Behind {
    static BEHIND: OnceLock<Behind> = OnceLock::new();
    BEHIND.get_or_init(|| {
        let (ask, asked) = std::sync::mpsc::channel::<Job>();
        let made = std::thread::Builder::new().name("larp-xefg-present".into()).spawn(move || {
            crate::host::frame_thread();
            for job in asked {
                let _over = Over;
                // The thread outlives a job that panics: one ending could still be handed a job it never does, and
                // the next `join` would wait for that for good.
                if std::panic::catch_unwind(std::panic::AssertUnwindSafe(job)).is_err() {
                    tracing::error!("XeFG: a present ended in a panic");
                }
            }
        });
        Behind { ask: made.is_ok().then_some(ask) }
    })
}

/// Has `job` done behind the caller, after the one before it; here and now if there is no thread for it.
pub(crate) fn run(job: impl FnOnce() + Send + 'static) {
    join();
    let Some(ask) = &behind().ask else { return job() };
    *BUSY.lock().unwrap_or_else(|e| e.into_inner()) = true;
    if let Err(std::sync::mpsc::SendError(job)) = ask.send(Box::new(job)) {
        let _over = Over;
        job();
    }
}

/// Waits for the job under way, if any.
pub(crate) fn join() {
    let started = Instant::now();
    let mut busy = BUSY.lock().unwrap_or_else(|e| e.into_inner());
    if !*busy {
        return;
    }
    while *busy {
        busy = IDLE.wait(busy).unwrap_or_else(|e| e.into_inner());
    }
    drop(busy);
    note(started.elapsed());
}

/// What the waits came to, said every 1000 of them.
fn note(waited: Duration) {
    static WAITED: Mutex<(u32, Duration, Duration)> = Mutex::new((0, Duration::ZERO, Duration::ZERO));
    let mut sum = WAITED.lock().unwrap_or_else(|e| e.into_inner());
    *sum = (sum.0 + 1, sum.1 + waited, sum.2.max(waited));
    if sum.0 == 1000 {
        tracing::info!(
            "XeFG: 1000 presents were still under way at the next one's start: waited {:.1} ms each, longest {:.1} ms",
            sum.1.as_secs_f64(),
            sum.2.as_secs_f64() * 1e3,
        );
        *sum = (0, Duration::ZERO, Duration::ZERO);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU32, Ordering::SeqCst};

    #[test]
    fn jobs_run_in_order_one_at_a_time_and_join_waits_for_the_last_even_if_it_panics() {
        let done = Arc::new(AtomicU32::new(0));
        for n in 0..50 {
            let at = done.clone();
            run(move || {
                std::thread::sleep(Duration::from_micros(200));
                assert_eq!(at.swap(n + 1, SeqCst), n);
            });
        }
        join();
        assert_eq!(done.load(SeqCst), 50);
        // A panic costs that job alone, however soon the next one comes.
        for n in 0..50 {
            run(|| panic!("a job that ends badly (expected in this test)"));
            let at = done.clone();
            run(move || at.store(99 + n, SeqCst));
            join();
            assert_eq!(done.load(SeqCst), 99 + n);
        }
    }
}
