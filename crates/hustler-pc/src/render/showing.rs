//! Which slots show which texture of the files' kind, from either side ([`Showing`]).
//!
//! When the engine begins to copy into such a texture, every slot that shows it is written anew, by the thread that records the copy. To look through all
//! slots there are for that took milliseconds in frames that were late already. So the slots of each texture are written down, too.
use std::sync::{Mutex, MutexGuard};

use super::fast::Map;

const SHARDS: usize = 64;

struct Entry<T> {
    /// Its object, or its address where the view has no object (0: nothing).
    what: u64,
    says: T,
    turn: u32,
}

pub(super) struct Showing<T> {
    slots: Box<[Mutex<Map<u32, Entry<T>>>]>,
    /// The slots that ever showed each of them and were not looked at since: some show something else by now, some are there twice.
    of: Box<[Mutex<Map<u64, Vec<u32>>>]>,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl<T: Clone> Showing<T> {
    pub(super) fn new() -> Self {
        Self { slots: (0..SHARDS).map(|_| Mutex::default()).collect(), of: (0..SHARDS).map(|_| Mutex::default()).collect() }
    }

    fn slot(&self, slot: u32) -> MutexGuard<'_, Map<u32, Entry<T>>> {
        lock(&self.slots[slot as usize % SHARDS])
    }

    fn of(&self, what: u64) -> MutexGuard<'_, Map<u64, Vec<u32>>> {
        // (Addresses and objects end in noughts.)
        lock(&self.of[(what.wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 58) as usize % SHARDS])
    }

    /// From its turn `turn` on the slot shows `what`.
    pub(super) fn note(&self, slot: u32, what: u64, says: T, turn: u32) {
        let before = self.slot(slot).insert(slot, Entry { what, says, turn });
        if what == 0 || before.is_some_and(|b| b.what == what) {
            return;
        }
        let mut of = self.of(what);
        let slots = of.entry(what).or_default();
        if slots.len() >= 16 && slots.len() == slots.capacity() {
            // (Before the list grows: those that show something else go. One that comes to show this just now is written behind it.)
            slots.sort_unstable();
            slots.dedup();
            slots.retain(|&s| self.slot(s).get(&s).is_some_and(|e| e.what == what));
        }
        slots.push(slot);
    }

    /// The slots that show one of these, with what was said of the view. `turn`: the turn a slot is in; one that has had another since shows something
    /// else by now, and is forgotten.
    pub(super) fn all_of(&self, whats: [u64; 2], turn: impl Fn(u32) -> u32) -> Vec<(u32, T)> {
        let mut all = Vec::new();
        for (n, &what) in whats.iter().enumerate() {
            if what == 0 || whats[..n].contains(&what) {
                continue;
            }
            let mut of = self.of(what);
            let Some(slots) = of.get_mut(&what) else { continue };
            slots.sort_unstable();
            slots.dedup();
            slots.retain(|&s| {
                let mut shard = self.slot(s);
                let Some(e) = shard.get(&s) else { return false };
                if e.turn.wrapping_sub(turn(s)) >= 1 << 31 {
                    shard.remove(&s);
                    return false;
                }
                if e.what == what {
                    all.push((s, e.says.clone()));
                }
                e.what == what
            });
            if slots.is_empty() {
                of.remove(&what);
            }
        }
        all
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Against looking through all of them, with a hundred thousand changes by chance.
    #[test]
    fn it_finds_what_a_look_at_all_slots_finds() {
        let s = Showing::new();
        let (mut plain, mut turns): (std::collections::BTreeMap<u32, (u64, u32, u32)>, Vec<u32>) = (Default::default(), vec![0; 500]);
        let mut state = 7u64;
        let mut chance = |n: u64| {
            state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            (state >> 33) % n
        };
        for i in 0..100_000u32 {
            let slot = chance(500) as u32;
            match chance(20) {
                0 => {
                    let two = [chance(40) << 8, chance(40) << 8];
                    let mut got = s.all_of(two, |s| turns[s as usize]);
                    got.sort_unstable();
                    plain.retain(|&slot, e| e.1.wrapping_sub(turns[slot as usize]) < 1 << 31);
                    let want: Vec<_> = plain.iter().filter(|(_, e)| e.0 != 0 && two.contains(&e.0)).map(|(&slot, e)| (slot, e.2)).collect();
                    assert_eq!(got, want);
                }
                // The slot shows something that nobody notes.
                1 => turns[slot as usize] += 1,
                _ => {
                    turns[slot as usize] += 1;
                    let what = chance(40) << 8;
                    s.note(slot, what, i, turns[slot as usize]);
                    plain.insert(slot, (what, turns[slot as usize], i));
                }
            }
        }
        // And the lists do not grow without end.
        let most = s.of.iter().flat_map(|m| lock(m).values().map(Vec::len).collect::<Vec<_>>()).max();
        assert!(most.is_some_and(|n| n <= 1024), "{most:?}");
    }

    /// For people: with as many slots as a drive has.
    #[test]
    #[ignore = "a measurement"]
    fn what_looking_costs() {
        let s = Showing::new();
        (0..50_000u32).for_each(|i| s.note(i, u64::from(i % 9000 + 1) << 8, [0u64; 12], 1));
        let began = std::time::Instant::now();
        let n: usize = (0..1000u64).map(|i| s.all_of([(i + 1) << 8, 0], |_| 1).len()).sum();
        println!("by the lists: {:.2} us each, {n} slots", began.elapsed().as_secs_f64() * 1e3);
        let began = std::time::Instant::now();
        let n: usize = (0..100u64).map(|i| s.slots.iter().map(|m| lock(m).iter().filter(|(_, e)| e.what == (i + 1) << 8).count()).sum::<usize>()).sum();
        println!("by all slots: {:.2} us each, {n} slots", began.elapsed().as_secs_f64() * 1e4);
        let began = std::time::Instant::now();
        (0..500_000u32).for_each(|i| s.note(i % 50_000, u64::from(i % 9001 + 1) << 8, [0u64; 12], 2));
        println!("a note: {:.0} ns", began.elapsed().as_secs_f64() * 1e9 / 5e5);
    }
}
