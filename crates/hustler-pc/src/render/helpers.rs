//! Threads that help with one piece of work in small parts, where somebody waits for the end of it (12/27: a frame's data on its way to the card took one
//! thread 4.3 ms, and the card began the frame no sooner). Who has the work does it himself, and they take parts of it as they come: if none of them
//! wakes in time, it is only as late as it would be without them.
//!
//! `LARP_PC_FRAME_HELPERS=n` (live): so many, [`USUAL`] otherwise, 0: none.
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::AcqRel, Ordering::Acquire, Ordering::Relaxed};
use std::sync::{Arc, Condvar, Mutex, PoisonError};

use super::live::Live;

static HELPERS: Live = Live::new("LARP_PC_FRAME_HELPERS");
/// (Three brought a frame's data to the card in 1.55 ms in place of 3.7, and not one more picture a second: nobody waited for it. 12/27, session n8.)
const USUAL: usize = 0;
const MOST: usize = 8;

/// A piece of work: `run(0)` to `run(parts - 1)`, each once.
struct Work {
    /// Lives until all parts are done, for [`each`] waits for that.
    run: *const (dyn Fn(usize) + Sync),
    parts: usize,
    next: AtomicUsize,
    done: AtomicUsize,
    failed: AtomicBool,
}

// SAFETY: what is behind `run` may be called from any thread, and is there as long as a part is left to be done.
unsafe impl Send for Work {}
// SAFETY: as above.
unsafe impl Sync for Work {}

impl Work {
    fn go(&self) {
        loop {
            let i = self.next.fetch_add(1, Relaxed);
            if i >= self.parts {
                return;
            }
            // SAFETY: part `i` is not done yet, so [`each`] has not returned.
            let ran = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unsafe { (*self.run)(i) }));
            if ran.is_err() {
                self.failed.store(true, Relaxed);
            }
            self.done.fetch_add(1, AcqRel);
        }
    }
}

/// Work that waits for helpers, each entry for one; and how many threads there are.
static ASKED: Mutex<(Vec<Arc<Work>>, usize)> = Mutex::new((Vec::new(), 0));
static CALL: Condvar = Condvar::new();

fn help() {
    loop {
        let work = {
            let mut asked = ASKED.lock().unwrap_or_else(PoisonError::into_inner);
            loop {
                match asked.0.pop() {
                    Some(work) => break work,
                    None => asked = CALL.wait(asked).unwrap_or_else(PoisonError::into_inner),
                }
            }
        };
        work.go();
    }
}

/// Calls `run` with 0 to `parts - 1`, on this thread and the helpers', and returns when all are done.
pub(super) fn each(parts: usize, run: &(dyn Fn(usize) + Sync)) {
    with(HELPERS.get().map_or(USUAL, |n| n as usize), parts, run);
}

pub(super) fn with(helpers: usize, parts: usize, run: &(dyn Fn(usize) + Sync)) {
    let helpers = helpers.min(MOST).min(parts.saturating_sub(1));
    if helpers == 0 {
        return (0..parts).for_each(run);
    }
    // SAFETY: only its lifetime is another's: this does not return before the last call of it has.
    let run = unsafe { std::mem::transmute::<*const (dyn Fn(usize) + Sync + '_), *const (dyn Fn(usize) + Sync + 'static)>(run) };
    let work = Arc::new(Work { run, parts, next: AtomicUsize::new(0), done: AtomicUsize::new(0), failed: AtomicBool::new(false) });
    {
        let mut asked = ASKED.lock().unwrap_or_else(PoisonError::into_inner);
        while asked.1 < helpers {
            if std::thread::Builder::new().name("pc-helper".into()).spawn(help).is_err() {
                break;
            }
            asked.1 += 1;
        }
        asked.0.extend((0..helpers).map(|_| work.clone()));
    }
    (0..helpers).for_each(|_| CALL.notify_one());
    work.go();
    // Nobody need come for it any more.
    ASKED.lock().unwrap_or_else(PoisonError::into_inner).0.retain(|w| !Arc::ptr_eq(w, &work));
    let mut looks = 0u32;
    while work.done.load(Acquire) < parts {
        looks += 1;
        if looks < 4000 { std::hint::spin_loop() } else { std::thread::yield_now() }
    }
    assert!(!work.failed.load(Relaxed), "a part of the work panicked");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_part_is_done_once_whoever_does_it() {
        std::thread::scope(|s| {
            for _ in 0..3 {
                s.spawn(|| {
                    // (Whatever is usual, here some help.)
                    for parts in (0..200).cycle().take(2000) {
                        let done: Vec<_> = (0..parts).map(|_| AtomicUsize::new(0)).collect();
                        with(3, parts, &|i| _ = done[i].fetch_add(1, Relaxed));
                        assert!(done.iter().all(|d| d.load(Relaxed) == 1));
                    }
                });
            }
        });
    }
}
