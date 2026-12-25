//! `std::sync` with locks that look a while before they sleep.
//!
//! The locks of std look for about half a microsecond, and not at all once
//! another thread sleeps for the same lock. Most of ours are held for a few
//! microseconds: on a fast drive threads slept for them 177 times a frame at
//! 163 places, half of those times 17 us or less, each with two thread
//! switches and a system call by who let the lock go. A sleeper also sends
//! the next ones to sleep.
//!
//! `LARP_LOCK_SPIN_US=<us>` (30 by default; 0 as std, 200 at most) is how long
//! a lock held by another is looked for. A free lock costs what it did. The
//! guards are std's, so its `Condvar` takes them.

pub use std::sync::*;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

/// How long to look; `u32::MAX`: not read yet.
static SPIN_US: AtomicU32 = AtomicU32::new(u32::MAX);

/// How long a held lock is looked for ([`self`]).
pub fn spin() -> Duration {
    let us = match SPIN_US.load(Ordering::Relaxed) {
        u32::MAX => {
            let us = std::env::var("LARP_LOCK_SPIN_US").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(30u32).min(200);
            SPIN_US.store(us, Ordering::Relaxed);
            us
        }
        us => us,
    };
    Duration::from_micros(us.into())
}

/// Tries `attempt` for `most`, with pauses that grow to about half a
/// microsecond: each try may take the lock's cache line from its holder.
fn soon<G>(most: Duration, mut attempt: impl FnMut() -> TryLockResult<G>) -> Option<LockResult<G>> {
    if most.is_zero() {
        return None;
    }
    let from = Instant::now();
    let mut pauses = 8;
    loop {
        for _ in 0..pauses {
            std::hint::spin_loop();
        }
        pauses = (pauses * 2).min(64);
        match attempt() {
            Ok(guard) => return Some(Ok(guard)),
            Err(TryLockError::Poisoned(e)) => return Some(Err(e)),
            Err(TryLockError::WouldBlock) => {}
        }
        if from.elapsed() >= most {
            return None;
        }
    }
}

/// `std::sync::Mutex` that looks before it sleeps ([`self`]).
#[derive(Default)]
#[repr(transparent)]
pub struct Mutex<T: ?Sized>(std::sync::Mutex<T>);

impl<T> Mutex<T> {
    pub const fn new(value: T) -> Mutex<T> {
        Mutex(std::sync::Mutex::new(value))
    }

    pub fn into_inner(self) -> LockResult<T> {
        self.0.into_inner()
    }
}

impl<T: ?Sized> Mutex<T> {
    #[inline]
    pub fn lock(&self) -> LockResult<MutexGuard<'_, T>> {
        match self.0.try_lock() {
            Ok(guard) => Ok(guard),
            Err(TryLockError::Poisoned(e)) => Err(e),
            Err(TryLockError::WouldBlock) => self.lock_held(),
        }
    }

    #[cold]
    fn lock_held(&self) -> LockResult<MutexGuard<'_, T>> {
        soon(spin(), || self.0.try_lock()).unwrap_or_else(|| self.0.lock())
    }

    #[inline]
    pub fn try_lock(&self) -> TryLockResult<MutexGuard<'_, T>> {
        self.0.try_lock()
    }

    pub fn get_mut(&mut self) -> LockResult<&mut T> {
        self.0.get_mut()
    }

    pub fn is_poisoned(&self) -> bool {
        self.0.is_poisoned()
    }

    pub fn clear_poison(&self) {
        self.0.clear_poison();
    }
}

impl<T> From<T> for Mutex<T> {
    fn from(value: T) -> Mutex<T> {
        Mutex::new(value)
    }
}

impl<T: ?Sized + std::fmt::Debug> std::fmt::Debug for Mutex<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

/// `std::sync::RwLock` that looks before it sleeps ([`self`]).
#[derive(Default)]
#[repr(transparent)]
pub struct RwLock<T: ?Sized>(std::sync::RwLock<T>);

impl<T> RwLock<T> {
    pub const fn new(value: T) -> RwLock<T> {
        RwLock(std::sync::RwLock::new(value))
    }

    pub fn into_inner(self) -> LockResult<T> {
        self.0.into_inner()
    }
}

impl<T: ?Sized> RwLock<T> {
    #[inline]
    pub fn read(&self) -> LockResult<RwLockReadGuard<'_, T>> {
        match self.0.try_read() {
            Ok(guard) => Ok(guard),
            Err(TryLockError::Poisoned(e)) => Err(e),
            Err(TryLockError::WouldBlock) => self.read_held(),
        }
    }

    #[cold]
    fn read_held(&self) -> LockResult<RwLockReadGuard<'_, T>> {
        soon(spin(), || self.0.try_read()).unwrap_or_else(|| self.0.read())
    }

    #[inline]
    pub fn write(&self) -> LockResult<RwLockWriteGuard<'_, T>> {
        match self.0.try_write() {
            Ok(guard) => Ok(guard),
            Err(TryLockError::Poisoned(e)) => Err(e),
            Err(TryLockError::WouldBlock) => self.write_held(),
        }
    }

    #[cold]
    fn write_held(&self) -> LockResult<RwLockWriteGuard<'_, T>> {
        soon(spin(), || self.0.try_write()).unwrap_or_else(|| self.0.write())
    }

    #[inline]
    pub fn try_read(&self) -> TryLockResult<RwLockReadGuard<'_, T>> {
        self.0.try_read()
    }

    #[inline]
    pub fn try_write(&self) -> TryLockResult<RwLockWriteGuard<'_, T>> {
        self.0.try_write()
    }

    pub fn get_mut(&mut self) -> LockResult<&mut T> {
        self.0.get_mut()
    }

    pub fn is_poisoned(&self) -> bool {
        self.0.is_poisoned()
    }

    pub fn clear_poison(&self) {
        self.0.clear_poison();
    }
}

impl<T> From<T> for RwLock<T> {
    fn from(value: T) -> RwLock<T> {
        RwLock::new(value)
    }
}

impl<T: ?Sized + std::fmt::Debug> std::fmt::Debug for RwLock<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_lock_keeps_the_others_out_with_and_without_a_look() {
        for us in [0, 30] {
            SPIN_US.store(us, Ordering::Relaxed);
            let (m, rw) = (Mutex::new(0u32), RwLock::new((0u32, 0u32)));
            std::thread::scope(|s| {
                for _ in 0..6 {
                    s.spawn(|| {
                        for i in 0..5000 {
                            *m.lock().unwrap() += 1;
                            if i % 4 == 0 {
                                let mut w = rw.write().unwrap();
                                w.0 += 1;
                                w.1 += 1;
                            } else {
                                let r = rw.read().unwrap();
                                assert_eq!(r.0, r.1);
                            }
                        }
                    });
                }
            });
            assert_eq!((*m.lock().unwrap(), *rw.read().unwrap()), (30_000, (7500, 7500)));
        }
    }

    #[test]
    fn a_look_ends_in_sleep_and_a_condvar_and_poison_work_as_with_std() {
        let pair = (Mutex::new(false), Condvar::new());
        std::thread::scope(|s| {
            let held = pair.0.lock().unwrap();
            s.spawn(|| {
                *pair.0.lock().unwrap() = true;
                pair.1.notify_all();
            });
            std::thread::sleep(Duration::from_millis(5));
            assert!(!*held);
            drop(pair.1.wait_while(held, |set| !*set).unwrap());
        });
        let m = Mutex::new(1);
        _ = std::thread::scope(|s| s.spawn(|| { let _g = m.lock().unwrap(); panic!("poison it") }).join());
        assert!(m.is_poisoned() && m.lock().is_err());
        assert_eq!(*m.lock().unwrap_or_else(PoisonError::into_inner), 1);
    }
}
