//! Of the title's large cache write-backs, only what the card does not hold
//! already goes up (`LARP_HEAP_UNCHANGED=0`: all of it).
//!
//! The title's frame heaps are written back whole once a frame, some ten
//! megabytes each, and a frame's buffer holds mostly the bytes it held the
//! last time it was that frame's turn (on the console the CPU and the card
//! share the memory, so nothing there cares). The feed copied all of it into
//! upload memory and the copy queue all of it into the card.
//!
//! Here a large write-back is held against a copy, in the PC's memory, of what
//! the last large write-back of the same place sent. Blocks that are equal are
//! left out; runs of others go through [`super::written`]'s ordinary path.
//! Every other announcement forgets the blocks it touches, before its bytes
//! are taken and again once they are queued, so a block counts as held only
//! when nothing else went there since.

use std::sync::atomic::{AtomicU8, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock, TryLockError};

/// What is compared, and left out, as one.
const BLOCK: usize = 256;
/// Title bytes are taken into a buffer of this many at a time and compared
/// there: a fault is caught, and what is kept is what was compared.
const CHUNK: usize = 4096;
/// Write-backs from here on are compared; smaller ones differ nearly always.
const LEAST: usize = 256 << 10;

pub(super) fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| !std::env::var("LARP_HEAP_UNCHANGED").is_ok_and(|v| v.trim() == "0"))
}

/// Equal bytes between two runs up to which they go up as one copy.
fn gap() -> usize {
    static GAP: OnceLock<usize> = OnceLock::new();
    *GAP.get_or_init(|| {
        let asked = std::env::var("LARP_HEAP_UNCHANGED_GAP").ok().and_then(|v| v.trim().parse::<usize>().ok());
        asked.unwrap_or(4096)
    })
}

/// What went up last, over the heap's range.
struct Sent {
    /// The heap's bytes by their offset; pages never compared stay untouched.
    bytes: Mutex<Box<[u8]>>,
    /// Per block: 1 when the card holds what `bytes` does.
    held: Box<[AtomicU8]>,
}

static SENT: OnceLock<Sent> = OnceLock::new();

/// Compared, sent of it, runs sent, write-backs not compared as another was.
static COUNTS: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];

impl Sent {
    fn new(len: usize) -> Self {
        Self {
            // Zeroed memory straight from the system, resident once touched.
            bytes: Mutex::new(vec![0u8; len].into_boxed_slice()),
            held: std::iter::repeat_with(|| AtomicU8::new(0)).take(len.div_ceil(BLOCK)).collect(),
        }
    }

    /// The blocks `[from, to)` touches (offsets) are not known any more.
    fn forget(&self, from: usize, to: usize) {
        for held in &self.held[from / BLOCK..to.div_ceil(BLOCK).min(self.held.len())] {
            held.store(0, Ordering::Release);
        }
    }

    /// Holds `[from, to)` (offsets) against what went up last, `take` giving
    /// the title's bytes at an offset, and hands the runs to send to `send`.
    /// False, with nothing sent: another write-back is being compared.
    fn changed(
        &self,
        (from, to): (usize, usize),
        gap: usize,
        mut take: impl FnMut(usize, &mut [u8]),
        mut send: impl FnMut(usize, usize),
    ) -> bool {
        let mut kept = match self.bytes.try_lock() {
            Ok(kept) => kept,
            Err(TryLockError::Poisoned(e)) => e.into_inner(),
            Err(TryLockError::WouldBlock) => return false,
        };
        let mut buffer = [0u8; CHUNK];
        let mut run: Option<(usize, usize)> = None;
        let mut at = from;
        while at < to {
            let end = (at / CHUNK * CHUNK + CHUNK).min(to);
            // Said to be held ahead of the bytes being read: an announcement
            // that comes in between forgets the block for good.
            let blocks = at / BLOCK..end.div_ceil(BLOCK);
            let mut was = [false; CHUNK / BLOCK];
            for (was, block) in was.iter_mut().zip(blocks.clone()) {
                // A block in part inside the range is never held.
                let whole = block * BLOCK >= from && (block + 1) * BLOCK <= to;
                *was = self.held[block].load(Ordering::Acquire) != 0 && whole;
                self.held[block].store(u8::from(whole), Ordering::Release);
            }
            std::sync::atomic::fence(Ordering::SeqCst);
            let new = &mut buffer[..end - at];
            take(at, new);
            for (&was, block) in was.iter().zip(blocks) {
                let (a, b) = ((block * BLOCK).max(at), ((block + 1) * BLOCK).min(end));
                let (new, old) = (&new[a - at..b - at], &mut kept[a..b]);
                if was && same(new, old) {
                    continue;
                }
                old.copy_from_slice(new);
                match &mut run {
                    Some((_, stop)) if a - *stop <= gap => *stop = b,
                    _ => {
                        if let Some((a, b)) = run.replace((a, b)) {
                            send(a, b);
                        }
                    }
                }
            }
            at = end;
        }
        drop(kept);
        if let Some((a, b)) = run {
            send(a, b);
        }
        true
    }
}

/// Whether two blocks are equal, looked at whole: a loop the compiler makes
/// wide loads of, without a call or a branch per word.
fn same(a: &[u8], b: &[u8]) -> bool {
    let (Ok(a), Ok(b)) = (<&[u8; BLOCK]>::try_from(a), <&[u8; BLOCK]>::try_from(b)) else {
        return a == b;
    };
    let mut differ = 0u8;
    for (a, b) in a.iter().zip(b) {
        differ |= a ^ b;
    }
    differ == 0
}

/// An announcement of `[address, end)` in a heap at `[start, stop)`: `send`s
/// (title addresses) what of it has to go up.
pub(super) fn announced(
    (address, end): (usize, usize),
    (start, stop): (usize, usize),
    write_back: bool,
    mut send: impl FnMut(usize, usize),
) {
    // Outside the heap, or no heap yet: as ever (nothing is known then).
    let (from, to) = (address.max(start), end.min(stop));
    if stop == 0 || from >= to {
        return send(address, end);
    }
    let sent = SENT.get_or_init(|| Sent::new(stop - start));
    if write_back && end - address >= LEAST && (from, to) == (address, end) {
        let mut count = (0, 0);
        let done = sent.changed(
            (from - start, to - start),
            gap(),
            |at, buffer| super::take(start + at, buffer.as_mut_ptr(), buffer.len()),
            |a, b| {
                count = (count.0 + b - a, count.1 + 1);
                send(start + a, start + b);
            },
        );
        if done {
            COUNTS[0].fetch_add((to - from) as u64, Ordering::Relaxed);
            COUNTS[1].fetch_add(count.0 as u64, Ordering::Relaxed);
            COUNTS[2].fetch_add(count.1, Ordering::Relaxed);
            return;
        }
        COUNTS[3].fetch_add(1, Ordering::Relaxed);
    }
    sent.forget(from - start, to - start);
    send(address, end);
    sent.forget(from - start, to - start);
}

pub(super) fn line(frames: f64) {
    if !on() {
        return;
    }
    let [compared, sent, runs, busy] = COUNTS.each_ref().map(|c| c.swap(0, Ordering::Relaxed) as f64 / frames);
    tracing::info!(
        "the title's large write-backs per frame (LARP_HEAP_UNCHANGED): {:.2} MB compared, {:.2} MB of them sent in {runs:.0} \
         copies, {busy:.2} write-backs sent whole as another was compared",
        compared / 1e6,
        sent / 1e6
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn runs(sent: &Sent, title: &[u8], range: (usize, usize), gap: usize) -> Vec<(usize, usize)> {
        let mut out = Vec::new();
        assert!(sent.changed(range, gap, |at, b| b.copy_from_slice(&title[at..at + b.len()]), |a, b| out.push((a, b))));
        out
    }

    #[test]
    fn only_what_changed_goes_up_again() {
        let mut title: Vec<u8> = (0..64 * 1024).map(|i| (i * 7 / 3) as u8).collect();
        let sent = Sent::new(title.len());
        let all = (0, title.len());
        assert_eq!(runs(&sent, &title, all, 0), [all]);
        assert_eq!(runs(&sent, &title, all, 0), []);
        title[5000] ^= 1;
        title[6000] ^= 1;
        title[60_000] ^= 1;
        assert_eq!(runs(&sent, &title, all, 0), [(4864, 5120), (5888, 6144), (59_904, 60_160)]);
        title[5000] ^= 1;
        title[6000] ^= 1;
        assert_eq!(runs(&sent, &title, all, 4096), [(4864, 6144)]);
        // The equal blocks between two runs went up too and stay known.
        assert_eq!(runs(&sent, &title, all, 4096), []);
    }

    #[test]
    fn what_another_announcement_touched_goes_up_even_if_equal() {
        let title = vec![9u8; 32 * 1024];
        let sent = Sent::new(title.len());
        runs(&sent, &title, (0, title.len()), 0);
        sent.forget(1000, 1100);
        assert_eq!(runs(&sent, &title, (0, title.len()), 0), [(768, 1280)]);
        assert_eq!(runs(&sent, &title, (0, title.len()), 0), []);
    }

    #[test]
    fn a_block_partly_in_the_range_always_goes_up() {
        let title = vec![9u8; 16 * 1024];
        let sent = Sent::new(title.len());
        for _ in 0..2 {
            let out = runs(&sent, &title, (100, 9000), 0);
            assert_eq!((out[0].0, out.last().unwrap().1), (100, 9000));
        }
        assert_eq!(runs(&sent, &title, (100, 9000), 0), [(100, 256), (8960, 9000)]);
    }

    /// The card's bytes, as the sends leave them, are the title's after every
    /// write-back, with small announcements and changes in between.
    #[test]
    fn the_card_holds_the_title_after_each_write_back() {
        let len = 128 * 1024;
        let (mut title, mut card) = (vec![0u8; len], vec![0xEEu8; len]);
        let sent = Sent::new(len);
        let mut x = 0x1234_5678u32;
        let mut next = |n: usize| {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            x as usize % n
        };
        for round in 0..300 {
            for _ in 0..next(20) {
                let (at, n) = (next(len - 300), 1 + next(299));
                let value = next(3) as u8;
                title[at..at + n].fill(value);
                if next(2) == 0 {
                    sent.forget(at, at + n);
                    // Half of these are written over before the write-back.
                    card[at..at + n].copy_from_slice(&title[at..at + n]);
                    sent.forget(at, at + n);
                    if next(2) == 0 {
                        title[at] = title[at].wrapping_add(1);
                    }
                }
            }
            let (from, to) = if round % 3 == 0 { (0, len) } else { (0, len / 2 + next(len / 2)) };
            for (a, b) in runs(&sent, &title, (from, to), [0, 4096][round % 2]) {
                card[a..b].copy_from_slice(&title[a..b]);
            }
            assert!(card[from..to] == title[from..to], "round {round}");
        }
    }
}
