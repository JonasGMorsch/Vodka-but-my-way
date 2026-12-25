//! Protect a whole request with a single priority change in each direction.
//! The two primaries share 60 ms of non-file time in a rolling 100 ms.
//! Admission is per read. Already admitted reads can overrun the allowance.

use super::{Destination, Job, set_worker_priority};
use std::cell::Cell;
use std::collections::VecDeque;
use larp_core::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::CloseHandle;
use windows_sys::Win32::System::Threading::{
    GetCurrentThreadId, OpenThread, SetThreadPriority, THREAD_SET_INFORMATION,
    THREAD_PRIORITY_ABOVE_NORMAL, THREAD_PRIORITY_HIGHEST, THREAD_PRIORITY_NORMAL,
};

const LIMIT: Duration = Duration::from_millis(60);
const WINDOW: Duration = Duration::from_millis(100);

pub(super) fn eligible(burst: bool, reader: usize, job: &Job) -> bool {
    !burst && reader < 2 && (job.class >= 2 || job.aged || matches!(job.into, Some(Destination::Buffer(_))))
}

#[derive(Default)]
struct Budget {
    spent: Duration,
    charges: VecDeque<(Instant, Duration)>,
}

impl Budget {
    fn available(&mut self, now: Instant) -> bool {
        while let Some(&(end, cost)) = self.charges.front() {
            if now - end < WINDOW { break; }
            self.charges.pop_front();
            self.spent -= cost;
        }
        self.spent < LIMIT
    }

    fn charge(&mut self, now: Instant, wall: Duration, file: Duration) -> (Duration, bool) {
        let cost = wall.saturating_sub(file);
        let available = self.available(now);
        self.spent += cost;
        self.charges.push_back((now, cost));
        (cost, available && self.spent >= LIMIT)
    }
}

// Acquired only outside lanes, before promotion or after restoration.
// Timestamp charges under the lock so concurrent finishes stay ordered.
static BUDGET: Mutex<Budget> = Mutex::new(Budget { spent: Duration::ZERO, charges: VecDeque::new() });

#[derive(Clone, Copy)]
enum Active {
    High { start: Instant, file: Duration },
    Fallback { refused: bool },
}

thread_local! {
    // Nested archive, recovery and store reads all use this worker's guard.
    static ACTIVE: Cell<Option<Active>> = const { Cell::new(None) };
}

// Time just the synchronous seek_read, including short and failed reads.
// Memory copies, unpacking and any preemption outside it still count.
#[inline]
pub(super) fn file_read<T>(read: impl FnOnce() -> T) -> T {
    let Some(Active::High { start, file }) = ACTIVE.get() else { return read() };
    let before = Instant::now();
    let result = read();
    ACTIVE.set(Some(Active::High { start, file: file + before.elapsed() }));
    result
}

fn restore() {
    if set_worker_priority(THREAD_PRIORITY_NORMAL, false) { return; }
    // SAFETY: retry with an independent handle to this reader only.
    unsafe {
        let thread = OpenThread(THREAD_SET_INFORMATION, 0, GetCurrentThreadId());
        if thread.is_null() || SetThreadPriority(thread, THREAD_PRIORITY_NORMAL) == 0 {
            tracing::error!("dstorage: reader priority restoration failed on both handles");
        }
        if !thread.is_null() { CloseHandle(thread); }
    }
}

// Never move a guard to another thread. Its drop also covers unwinding.
pub(super) struct Guard(std::marker::PhantomData<*mut ()>);

pub(super) fn raise() -> Guard {
    let available = BUDGET.lock().unwrap_or_else(|e| e.into_inner()).available(Instant::now());
    raise_with(available)
}

fn raise_with(available: bool) -> Guard {
    debug_assert!(ACTIVE.get().is_none());
    if available && set_worker_priority(THREAD_PRIORITY_HIGHEST, false) {
        ACTIVE.set(Some(Active::High { start: Instant::now(), file: Duration::ZERO }));
    } else if set_worker_priority(THREAD_PRIORITY_ABOVE_NORMAL, false) {
        // Keep at least the legacy urgent primary lift on budget refusal.
        ACTIVE.set(Some(Active::Fallback { refused: !available }));
    } else {
        // An earlier large-host read may have left the worker at +1.
        restore();
        if !available { super::score::shield(None); }
    }
    Guard(std::marker::PhantomData)
}

// Helpers can own lanes and the landing score mutex at below-normal
// priority. Keep the guard on uncontended updates only. A contended
// update relinquishes it once, before the blocking lock acquisition.
fn try_protected<'a, T>(mutex: &'a Mutex<T>, guard: &mut Option<Guard>) -> Option<MutexGuard<'a, T>> {
    guard.as_ref()?;
    match mutex.try_lock() {
        Ok(locked) => Some(locked),
        Err(std::sync::TryLockError::Poisoned(e)) => Some(e.into_inner()),
        Err(std::sync::TryLockError::WouldBlock) => {
            drop(guard.take());
            None
        }
    }
}

pub(super) fn lock<'a, T>(mutex: &'a Mutex<T>, guard: &mut Option<Guard>) -> MutexGuard<'a, T> {
    try_protected(mutex, guard).unwrap_or_else(|| soon(mutex, spin()))
}

/// `LARP_DSTORAGE_SPIN_US` (0, off, by default; 100 at most): how long a
/// worker looks for the lanes before it sleeps for them, some 40 times a frame
/// on a fast drive, for a lock held a few microseconds.
fn spin() -> Duration {
    static US: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    Duration::from_micros(*US.get_or_init(|| {
        std::env::var("LARP_DSTORAGE_SPIN_US").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(0).min(100)
    }))
}

/// `mutex`, looked for at most `most` before sleeping for it.
fn soon<T>(mutex: &Mutex<T>, most: Duration) -> MutexGuard<'_, T> {
    if !most.is_zero() {
        let until = Instant::now() + most;
        while Instant::now() < until {
            // Few tries, each a write to the lock's line, with pauses between.
            match mutex.try_lock() {
                Ok(locked) => return locked,
                Err(std::sync::TryLockError::Poisoned(e)) => return e.into_inner(),
                Err(std::sync::TryLockError::WouldBlock) => (0..32).for_each(|_| std::hint::spin_loop()),
            }
        }
    }
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

// A transient resource failure can require a long explicit sleep. End
// protection permanently for this read before entering the retry backoff.
pub(super) fn retry_wait(delay: Duration) {
    end();
    std::thread::sleep(delay);
}

fn end() {
    match ACTIVE.take() {
        Some(Active::High { start, file }) => {
            // Demotion can itself deschedule us. Stop the clock first.
            let wall = start.elapsed();
            restore();
            let (charged, expired) = BUDGET.lock().unwrap_or_else(|e| e.into_inner())
                .charge(Instant::now(), wall, file);
            super::score::shield(Some((charged, wall, expired)));
        }
        Some(Active::Fallback { refused }) => {
            restore();
            if refused { super::score::shield(None); }
        }
        None => {}
    }
}

impl Drop for Guard {
    fn drop(&mut self) {
        end();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lock_looked_for_is_held_by_one_at_a_time() {
        let mutex = Mutex::new(0u32);
        std::thread::scope(|s| {
            for _ in 0..6 {
                s.spawn(|| (0..2000).for_each(|i| *soon(&mutex, Duration::from_micros(i % 3 * 5)) += 1));
            }
        });
        assert_eq!(*soon(&mutex, Duration::ZERO), 12_000);
    }

    #[test]
    fn one_raise_covers_file_and_restores_on_errors_backoff_and_unwind() {
        std::thread::spawn(|| {
            use windows_sys::Win32::System::Threading::{GetCurrentThread, GetThreadPriority};
            assert!(set_worker_priority(THREAD_PRIORITY_NORMAL, false));
            // SAFETY: the pseudo-handle denotes the isolated test thread.
            let priority = || unsafe { GetThreadPriority(GetCurrentThread()) };
            let fail = || -> Result<(), ()> {
                let _guard = raise_with(true);
                let result = file_read(|| {
                    assert_eq!(priority(), THREAD_PRIORITY_HIGHEST);
                    Err(())
                });
                assert_eq!(priority(), THREAD_PRIORITY_HIGHEST);
                result
            };
            assert_eq!(fail(), Err(()));
            assert_eq!(priority(), THREAD_PRIORITY_NORMAL);
            let unwind = std::panic::catch_unwind(|| {
                let _guard = raise_with(true);
                panic!("exercise cleanup");
            });
            assert!(unwind.is_err());
            assert_eq!(priority(), THREAD_PRIORITY_NORMAL);
            let guard = raise_with(false);
            assert_eq!(priority(), THREAD_PRIORITY_ABOVE_NORMAL);
            retry_wait(Duration::ZERO);
            assert_eq!(priority(), THREAD_PRIORITY_NORMAL);
            drop(guard);
            assert_eq!(priority(), THREAD_PRIORITY_NORMAL);
        }).join().unwrap();
    }

    #[test]
    fn contention_relinquishes_the_guard_before_the_worker_can_block() {
        std::thread::spawn(|| {
            use windows_sys::Win32::System::Threading::{GetCurrentThread, GetThreadPriority};
            // SAFETY: the pseudo-handle denotes the isolated test thread.
            let priority = || unsafe { GetThreadPriority(GetCurrentThread()) };
            let mutex = Mutex::new(());
            let mut guard = Some(raise_with(true));
            let held = lock(&mutex, &mut guard);
            assert_eq!(priority(), THREAD_PRIORITY_HIGHEST);
            assert!(try_protected(&mutex, &mut guard).is_none());
            assert!(guard.is_none());
            assert_eq!(priority(), THREAD_PRIORITY_NORMAL);
            drop(held);
        }).join().unwrap();
    }

    #[test]
    fn two_readers_share_a_rolling_allowance_and_charge_the_last_overrun() {
        let mut b = Budget::default();
        let at = Instant::now();
        let ms = Duration::from_millis;
        assert_eq!(b.charge(at, ms(90), ms(50)), (ms(40), false));
        assert!(b.available(at + ms(20)));
        assert_eq!(b.charge(at + ms(30), ms(24), ms(3)), (ms(21), true));
        assert!(!b.available(at + ms(99)));
        assert!(b.available(at + ms(100)));
        assert_eq!(b.spent, ms(21));
        assert!(b.available(at + ms(130)));
        assert_eq!(b.spent, Duration::ZERO);
    }
}
