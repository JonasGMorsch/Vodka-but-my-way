//! Where in the title's heap the card wrote not long ago.
//!
//! The heap's copy in the card's memory is written by the card too, and not
//! only in the ranges the title names as the card's ([`super::cards_own`]):
//! shaders fill records and counts in the transient pages. Title memory
//! never learns of it, so there it must not be asked what a draw's record
//! says, and its bytes must not go up over the card's.
//!
//! A byte for each [`GRAIN`] bytes of the heap, with the time of the last
//! list that was recorded to write there, in steps of [`STEP`] frames. A
//! place stays the card's for [`KEEP`] steps: the lists of a frame are
//! recorded side by side, and the one that draws can be recorded before the
//! one that writes.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU8, AtomicU32, Ordering::Relaxed};

pub(super) const GRAIN: usize = 16;
/// Frames in a step (2^this).
const STEP: u32 = 5;
/// How many steps a place stays the card's (of 255: they come round).
const KEEP: u8 = 8;

static FRAMES: AtomicU32 = AtomicU32::new(0);
static MAP: OnceLock<Map> = OnceLock::new();

struct Map {
    start: usize,
    grains: Box<[AtomicU8]>,
}

/// 1 to 255.
fn step(frames: u32) -> u8 {
    ((frames >> STEP) % 255) as u8 + 1
}

fn recent(mark: u8, now: u8) -> bool {
    // (Both 1 to 255, a circle of 255.)
    mark != 0 && (u16::from(now) + 255 - u16::from(mark)) % 255 < u16::from(KEEP)
}

impl Map {
    fn new(start: usize, len: usize) -> Self {
        Self { start, grains: std::iter::repeat_with(|| AtomicU8::new(0)).take(len.div_ceil(GRAIN)).collect() }
    }

    fn grains(&self, from: usize, to: usize) -> &[AtomicU8] {
        let end = self.grains.len();
        let a = (from.saturating_sub(self.start) / GRAIN).min(end);
        let b = to.saturating_sub(self.start).div_ceil(GRAIN).min(end);
        &self.grains[a.min(b)..b]
    }

    fn wrote(&self, from: usize, to: usize, now: u8) {
        for grain in self.grains(from, to) {
            // (A look first: the same places are named again and again, by
            // many threads.)
            if grain.load(Relaxed) != now {
                grain.store(now, Relaxed);
            }
        }
    }

    fn touches(&self, from: usize, to: usize, now: u8) -> bool {
        self.grains(from, to).iter().any(|grain| recent(grain.load(Relaxed), now))
    }
}

pub(super) fn open(start: usize, len: usize) {
    MAP.get_or_init(|| Map::new(start, len));
}

pub(super) fn frame() {
    FRAMES.fetch_add(1, Relaxed);
}

/// A list is recorded whose shaders or copies write `[from, to)`.
pub(super) fn wrote(from: usize, to: usize) {
    if let Some(map) = MAP.get() {
        map.wrote(from, to, step(FRAMES.load(Relaxed)));
    }
}

/// Whether the card wrote in `[from, to)` of title memory lately, or that is
/// not known.
pub(super) fn touches(from: usize, to: usize) -> bool {
    MAP.get().is_none_or(|map| map.touches(from, to, step(FRAMES.load(Relaxed))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_is_the_cards_for_a_while() {
        let map = Map::new(0x1000, 0x1000);
        let at = |frames| step(frames);
        map.wrote(0x1020, 0x1024, at(0));
        assert!(map.touches(0x102c, 0x1030, at(0)), "the same 16 bytes");
        assert!(!map.touches(0x1010, 0x1020, at(0)) && !map.touches(0x1030, 0x1100, at(0)));
        assert!(map.touches(0x1000, 0x2000, at(u32::from(KEEP - 1) << STEP)));
        assert!(!map.touches(0x1000, 0x2000, at(u32::from(KEEP) << STEP)));
        // Over the end of the circle.
        map.wrote(0x1f00, 0x9999, at(254 << STEP));
        assert!(map.touches(0x1ff0, 0x2000, at(256 << STEP)));
        // Outside the heap: nothing, and no panic.
        map.wrote(0, 0x1000, at(0));
        map.wrote(0x2000, 0x3000, at(0));
        assert!(!map.touches(0x1000, 0x1010, at(0)));
    }
}
