//! Textures the engine draws into, made before it wants them (`docs/PC_RENDER.md`, "Textures").
//!
//! While one drives, the engine makes a new shadow map for lamp after lamp, up to one a frame, and each is made where it is first cleared: by a thread
//! that records a frame the others wait for. Windows gives such a texture memory of its own, one after the other for all who ask. That takes a
//! millisecond as a rule, and 13 to 33 where the files' textures and buffers ask as well: when the camera starts to move. They come in a few shapes. So
//! of a shape that was made more than once some lie ready ([`Ahead`]), with nothing in them, as Windows gives them to anybody.
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::{Condvar, LazyLock, Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// So many of a shape lie ready at the most.
const EACH: usize = 4;
/// And so many bytes of all shapes together, on a card of 16 GB ([`super::by_card`]); one with more than the second is never made ahead.
const MOST: u64 = 160 << 20;
const LARGEST: u64 = 24 << 20;
/// A shape nobody wanted for so long is forgotten.
const FORGOTTEN: Duration = Duration::from_secs(30);
/// Where there is no room for one of a shape that is wanted, one of a shape goes that was wanted last so much earlier. (The world's beginning wants
/// large ones, none of them ever again. They were in the way of the lamps for half a minute.)
const EARLIER: Duration = Duration::from_secs(2);

/// `LARP_PC_TARGETS_AHEAD=<n>`: so many of a shape in place of [`EACH`]; 0: none, every texture is made when it is wanted.
fn each() -> usize {
    static SET: LazyLock<usize> = LazyLock::new(|| std::env::var("LARP_PC_TARGETS_AHEAD").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(EACH));
    *SET
}

struct Shape<T> {
    wanted: u32,
    last: Instant,
    bytes: u64,
    ready: Vec<T>,
    /// The card would not: it is not asked again.
    refused: bool,
}

/// What lies ready, by shape (`K`: all that a texture is made from).
pub(super) struct Ahead<K, T> {
    all: Mutex<HashMap<K, Shape<T>>>,
    more: Condvar,
    /// Somebody makes them.
    at_work: AtomicBool,
    /// Taken from here; of a shape that was known, but none lay ready.
    pub(super) found: AtomicU64,
    pub(super) lacked: AtomicU64,
}

impl<K, T> Default for Ahead<K, T> {
    fn default() -> Self {
        Ahead { all: Mutex::default(), more: Condvar::new(), at_work: AtomicBool::new(false), found: AtomicU64::new(0), lacked: AtomicU64::new(0) }
    }
}

impl<K: std::hash::Hash + Eq + Clone, T> Ahead<K, T> {
    fn all(&self) -> MutexGuard<'_, HashMap<K, Shape<T>>> {
        self.all.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Somebody wants one like this now: one that lies ready.
    pub(super) fn take(&self, key: &K) -> Option<T> {
        if !self.at_work.load(Relaxed) {
            return None;
        }
        let mut all = self.all();
        let (one, known) = match all.get_mut(key) {
            Some(s) => {
                (s.wanted, s.last) = (s.wanted.saturating_add(1), Instant::now());
                (s.ready.pop(), true)
            }
            None => {
                all.insert(key.clone(), Shape { wanted: 1, last: Instant::now(), bytes: 0, ready: Vec::new(), refused: false });
                (None, false)
            }
        };
        drop(all);
        if known {
            if one.is_some() { &self.found } else { &self.lacked }.fetch_add(1, Relaxed);
            self.more.notify_one();
        }
        one
    }

    /// The shape of which one is to be made next: the one with the fewest that was wanted twice and for which there is room, or will be once one each
    /// of those goes that come with it ([`EARLIER`]).
    fn next(all: &HashMap<K, Shape<T>>, each: usize) -> Option<(K, Vec<K>)> {
        let there: u64 = all.values().map(|s| s.bytes * s.ready.len() as u64).sum();
        let mut wanted: Vec<_> = all.iter().filter(|(_, s)| s.wanted > 1 && !s.refused && s.ready.len() < each && s.bytes <= LARGEST).collect();
        wanted.sort_by_key(|(_, s)| (s.ready.len(), std::cmp::Reverse(s.last)));
        let most = if cfg!(test) { MOST } else { super::by_card::What::Ready.here() };
        wanted.into_iter().find_map(|(key, shape)| {
            let mut over = (there + shape.bytes).saturating_sub(most);
            let mut others: Vec<_> = all.iter().filter(|(_, s)| !s.ready.is_empty() && s.last + EARLIER < shape.last).collect();
            others.sort_by_key(|(_, s)| s.last);
            let mut going = Vec::new();
            for (k, s) in others {
                for _ in 0..s.ready.len() {
                    if over == 0 {
                        break;
                    }
                    over = over.saturating_sub(s.bytes);
                    going.push(k.clone());
                }
            }
            (over == 0).then(|| (key.clone(), going))
        })
    }

    /// Makes them until the process ends. `make`: one, and its bytes; `short`: the card's memory is short.
    pub(super) fn work(&self, make: impl Fn(&K) -> Option<(T, u64)>, short: impl Fn() -> bool) {
        if each() == 0 {
            return;
        }
        self.at_work.store(true, Relaxed);
        loop {
            self.turn(each(), &make, &short);
            let all = self.all();
            if Self::next(&all, each()).is_none() || short() {
                drop(self.more.wait_timeout(all, Duration::from_secs(1)));
            }
        }
    }

    /// Makes one, if one is wanted; what is not wanted any more goes.
    fn turn(&self, each: usize, make: &impl Fn(&K) -> Option<(T, u64)>, short: &impl Fn() -> bool) {
        let mut gone = Vec::new();
        let key = {
            let mut all = self.all();
            if short() {
                gone.extend(all.values_mut().flat_map(|s| s.ready.drain(..)));
                None
            } else {
                all.retain(|_, s| {
                    let stays = s.last.elapsed() < FORGOTTEN;
                    if !stays {
                        gone.append(&mut s.ready);
                    }
                    stays
                });
                Self::next(&all, each).map(|(key, going)| {
                    going.iter().for_each(|k| gone.extend(all.get_mut(k).and_then(|s| s.ready.pop())));
                    key
                })
            }
        };
        // (Without the lock, both: Windows takes its time over them.)
        drop(gone);
        let Some(key) = key else { return };
        let made = make(&key);
        if let Some(s) = self.all().get_mut(&key) {
            match made {
                Some((one, bytes)) => {
                    s.bytes = bytes;
                    // (Too large to keep many: the one there is stays.)
                    s.ready.push(one);
                }
                None => s.refused = true,
            }
        }
    }

    /// How many lie ready, and of how many shapes there are any.
    pub(super) fn there(&self) -> (usize, usize) {
        let all = self.all();
        (all.values().map(|s| s.ready.len()).sum(), all.values().filter(|s| !s.ready.is_empty()).count())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shape_that_was_wanted_twice_lies_ready_the_third_time() {
        let a: Ahead<u32, u32> = Ahead::default();
        // (Nobody makes any yet: nothing is written down.)
        assert!(a.take(&7).is_none() && a.all().is_empty());
        a.at_work.store(true, Relaxed);
        let made = std::cell::Cell::new(0);
        let make = |k: &u32| {
            made.set(made.get() + 1);
            (*k != 9).then_some((made.get(), 1 << 20))
        };
        let turns = |n: u32| (0..n).for_each(|_| a.turn(2, &make, &|| false));
        assert!(a.take(&7).is_none() && a.take(&8).is_none());
        turns(3);
        assert_eq!((made.get(), a.there()), (0, (0, 0)));
        assert!(a.take(&7).is_none());
        turns(5);
        assert_eq!((made.get(), a.there()), (2, (2, 1)));
        assert!(a.take(&7).is_some() && a.take(&7).is_some() && a.take(&7).is_none());
        assert_eq!((a.found.load(Relaxed), a.lacked.load(Relaxed)), (2, 2));
        // What the card would not make is asked for once.
        turns(5);
        (0..2).for_each(|_| assert!(a.take(&9).is_none()));
        let before = made.get();
        turns(4);
        assert_eq!(made.get(), before + 1);
        // The card's memory is short: they go.
        a.turn(2, &make, &|| true);
        assert_eq!(a.there(), (0, 0));
    }

    #[test]
    fn what_lies_ready_has_a_most() {
        let a: Ahead<u32, u64> = Ahead::default();
        a.at_work.store(true, Relaxed);
        let make = |k: &u32| Some((0, u64::from(*k) << 20));
        for k in [20, 21, 30] {
            (0..2).for_each(|_| assert!(a.take(&k).is_none()));
        }
        (0..40).for_each(|_| a.turn(8, &make, &|| false));
        let all = a.all();
        // (How large one is shows with the first: of one too large that one is all there is.)
        assert_eq!(all[&30].ready.len(), 1);
        assert!(all.values().map(|s| s.bytes * s.ready.len() as u64).sum::<u64>() <= MOST + LARGEST);
    }

    #[test]
    fn what_was_wanted_long_ago_makes_room() {
        let a: Ahead<u32, u64> = Ahead::default();
        a.at_work.store(true, Relaxed);
        let make = |k: &u32| Some((0, u64::from(*k) << 20));
        let ready = || {
            let all = a.all();
            (all[&8].ready.len(), all[&20].ready.len())
        };
        (0..2).for_each(|_| assert!(a.take(&20).is_none()));
        (0..20).for_each(|_| a.turn(16, &make, &|| false));
        assert_eq!(a.there().0, (MOST >> 20) as usize / 20);
        // One wanted at the same time gets none of that room (but the first, whose size nobody knows); one wanted later does.
        (0..2).for_each(|_| assert!(a.take(&8).is_none()));
        (0..20).for_each(|_| a.turn(4, &make, &|| false));
        assert_eq!(ready(), (1, (MOST >> 20) as usize / 20));
        a.all().get_mut(&20).unwrap().last -= 2 * EARLIER;
        (0..20).for_each(|_| a.turn(4, &make, &|| false));
        assert_eq!(ready(), (4, (MOST >> 20) as usize / 20 - 2));
    }
}
