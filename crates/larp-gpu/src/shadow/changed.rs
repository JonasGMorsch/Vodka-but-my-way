//! Of a buffer object the title closes again and again, only what changed
//! goes up (`LARP_OBJECT_CHANGED=1`).
//!
//! The title's unlock names no written range, so a close sent the whole
//! object. In a drive some thirty objects of half a megabyte to two and a
//! half are closed every other frame, 17 MB a frame, with nine tenths of
//! their bytes as they were at the close before. Here a copy that is closed
//! often keeps, in the PC's memory, the bytes its newest upload left on the
//! card; a close holds the title's bytes against them and sends the runs
//! that differ.
//!
//! Whose copies, and why what is kept is what the card holds: as for
//! [`super::unchanged`]. The layer's uploads are the only writers of a
//! buffer object's copy while the object is in its class, uploads are
//! numbered as they are cut, and the bytes kept count only while no other
//! upload was cut since. They change under the copy's own lock
//! (`Shadow::closing`) alone.

use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};

/// What is compared, and left out, as one.
const BLOCK: usize = 256;
/// Title bytes taken into memory of ours at a time.
const CHUNK: usize = 4096;
/// Equal bytes between two runs up to which they go up as one copy.
const GAP: usize = 4096;
/// Smaller objects go up whole.
const LEAST: u64 = 64 << 10;
/// What all copies keep together, at most.
const MOST_KEPT: u64 = 512 << 20;
/// Closes passed over before the first look: an object written once or
/// twice more after its first use keeps nothing.
const FIRST_PASS: u8 = 2;
/// Doublings of the closes passed over after one that changed mostly.
const MOST_MISSES: u8 = 6;

pub(super) fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| super::copy_off_lock() && std::env::var("LARP_OBJECT_CHANGED").is_ok_and(|v| v.trim() == "1"))
}

static KEPT_BYTES: AtomicU64 = AtomicU64::new(0);
/// Closes compared, their bytes, the bytes sent of them, the runs.
static COUNTS: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];

/// What a copy keeps for it.
pub(super) struct Kept(Mutex<State>);

struct State {
    /// The bytes on the card once upload `cut` is there (empty: none kept).
    bytes: Vec<u8>,
    cut: u64,
    pass: u8,
    misses: u8,
}

/// How a close goes up.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Close {
    /// Whole, as ever.
    Whole,
    /// These runs of the bytes kept (offset, length), none if nothing
    /// changed.
    Runs(Vec<(usize, usize)>),
}

impl Kept {
    pub(super) const fn new() -> Kept {
        Kept(Mutex::new(State { bytes: Vec::new(), cut: 0, pass: FIRST_PASS, misses: 0 }))
    }

    /// A close of a copy of `len` bytes whose newest upload is `newest`:
    /// `read` gives the title's bytes at an offset (false: not readable).
    /// The caller sends what comes back and notes it ([`Kept::sent`]).
    fn close(&self, len: usize, newest: u64, mut read: impl FnMut(usize, &mut [u8]) -> bool) -> Close {
        let s = &mut *self.0.lock().unwrap_or_else(|e| e.into_inner());
        if s.pass > 0 {
            s.pass -= 1;
            return Close::Whole;
        }
        let known = s.bytes.len() == len && s.cut == newest;
        // Whatever comes of this close, the bytes count again only once its
        // uploads are noted.
        s.cut = 0;
        if s.bytes.len() != len {
            if KEPT_BYTES.load(Relaxed) + len as u64 > MOST_KEPT {
                s.pass = u8::MAX;
                return Close::Whole;
            }
            KEPT_BYTES.fetch_add(len as u64, Relaxed);
            KEPT_BYTES.fetch_sub(s.bytes.len() as u64, Relaxed);
            s.bytes = vec![0; len];
        }
        if !known {
            if !read(0, &mut s.bytes) {
                return Close::Whole;
            }
            return Close::Runs(vec![(0, len)]);
        }
        let mut buffer = [0u8; CHUNK];
        let mut runs: Vec<(usize, usize)> = Vec::new();
        let mut sent = 0;
        for (n, kept) in s.bytes.chunks_mut(CHUNK).enumerate() {
            let at = n * CHUNK;
            let new = &mut buffer[..kept.len()];
            if !read(at, new) {
                return Close::Whole;
            }
            for (i, (new, old)) in new.chunks(BLOCK).zip(kept.chunks_mut(BLOCK)).enumerate() {
                if same(new, old) {
                    continue;
                }
                old.copy_from_slice(new);
                let (from, to) = (at + i * BLOCK, at + i * BLOCK + new.len());
                match runs.last_mut() {
                    Some((start, long)) if from - (*start + *long) <= GAP => {
                        sent += to - (*start + *long);
                        *long = to - *start;
                    }
                    _ => {
                        sent += to - from;
                        runs.push((from, to - from));
                    }
                }
            }
        }
        if sent * 2 > len {
            s.misses = (s.misses + 1).min(MOST_MISSES);
            s.pass = (1 << s.misses) - 1;
        } else {
            s.misses = 0;
        }
        for (count, n) in COUNTS.iter().zip([1, len, sent, runs.len()]) {
            count.fetch_add(n as u64, Relaxed);
        }
        Close::Runs(runs)
    }

    /// The runs of the close are cut, the last as `cut` (or, with none, the
    /// newest upload still is `cut`): the card will hold the bytes kept.
    pub(super) fn sent(&self, cut: u64) {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).cut = cut;
    }

    /// The bytes kept, for the runs' copies.
    pub(super) fn with<R>(&self, f: impl FnOnce(&[u8]) -> R) -> R {
        f(&self.0.lock().unwrap_or_else(|e| e.into_inner()).bytes)
    }
}

impl Drop for Kept {
    fn drop(&mut self) {
        let s = self.0.get_mut().unwrap_or_else(|e| e.into_inner());
        KEPT_BYTES.fetch_sub(s.bytes.len() as u64, Relaxed);
    }
}

/// Whether two blocks are equal, looked at whole (a loop the compiler makes
/// wide loads of).
fn same(a: &[u8], b: &[u8]) -> bool {
    let (Ok(a), Ok(b)) = (<&[u8; BLOCK]>::try_from(a), <&[u8; BLOCK]>::try_from(b)) else {
        return a == b;
    };
    a.iter().zip(b).fold(0u8, |d, (a, b)| d | (a ^ b)) == 0
}

/// How the close of `shadow` goes up, its own lock held (`Shadow::closing`).
pub(super) fn close(shadow: &super::Shadow) -> Close {
    let Some(object) = &shadow.uploaded else { return Close::Whole };
    if !on() || shadow.len < LEAST || !object.in_class() || shadow.object_direct.is_some() || shadow.readback.is_some() {
        return Close::Whole;
    }
    let how = shadow.kept.close(object.len, shadow.sent.newest(), |at, into| {
        crate::host::read_title((object.start + at) as *const u8, into)
    });
    // (Asked after the bytes are read, as `unchanged::same` does.)
    if object.in_class() { how } else { Close::Whole }
}

pub(super) fn line(frames: f64) {
    if !on() {
        return;
    }
    let [closes, bytes, sent, runs] = COUNTS.each_ref().map(|c| c.swap(0, Relaxed) as f64 / frames);
    tracing::info!(
        "buffer objects' closes per frame (LARP_OBJECT_CHANGED): {closes:.1} compared of {:.2} MB, {:.2} MB of them sent in {runs:.0} \
         copies; {:.0} MB kept",
        bytes / 1e6,
        sent / 1e6,
        KEPT_BYTES.load(Relaxed) as f64 / 1e6
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_card_holds_the_title_after_every_close() {
        let len = 200_100;
        let (mut title, mut card) = (vec![1u8; len], vec![0xEEu8; len]);
        let kept = Kept::new();
        let (mut x, mut cuts, mut whole, mut parts) = (0x9E37_79B9u32, 0u64, 0, 0);
        let mut next = |n: usize| {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            x as usize % n
        };
        for round in 0..500 {
            let changes = if round % 50 == 49 { 4000 } else { next(12) };
            for _ in 0..changes {
                let at = next(len);
                title[at] = title[at].wrapping_add(1);
            }
            // Now and then another upload of the copy, which the bytes kept
            // do not know of.
            if next(20) == 0 {
                cuts += 1;
                card.copy_from_slice(&title);
                title[next(len)] ^= 1;
            }
            let how = kept.close(len, cuts, |at, into| {
                into.copy_from_slice(&title[at..at + into.len()]);
                true
            });
            match how {
                Close::Whole => {
                    cuts += 1;
                    whole += 1;
                    card.copy_from_slice(&title);
                }
                Close::Runs(runs) => {
                    parts += usize::from(runs != [(0, len)]);
                    kept.with(|bytes| {
                        for &(at, n) in &runs {
                            cuts += 1;
                            card[at..at + n].copy_from_slice(&bytes[at..at + n]);
                        }
                    });
                    kept.sent(cuts);
                }
            }
            assert!(card == title, "round {round}");
        }
        assert!(parts > 300 && whole > 5, "{parts} in parts, {whole} whole");
    }

    #[test]
    fn a_page_that_cannot_be_read_goes_the_old_way_and_forgets() {
        let len = 100_000;
        let kept = Kept::new();
        let good = |_: usize, into: &mut [u8]| {
            into.fill(3);
            true
        };
        for _ in 0..FIRST_PASS {
            assert_eq!(kept.close(len, 1, good), Close::Whole);
        }
        assert_eq!(kept.close(len, 1, good), Close::Runs(vec![(0, len)]));
        kept.sent(2);
        assert_eq!(kept.close(len, 2, good), Close::Runs(vec![]));
        kept.sent(2);
        assert_eq!(kept.close(len, 2, |at, into| at < 50_000 && good(at, into)), Close::Whole);
        assert_eq!(kept.close(len, 3, good), Close::Runs(vec![(0, len)]));
    }
}
