//! Of a buffer object the title closes again and again, only what changed
//! goes up (`LARP_OBJECT_CHANGED=0` sends it whole).
//!
//! The title's unlock names no written range, so a close sent the whole
//! object. In a drive some thirty objects of half a megabyte to two and a
//! half are closed every other frame, 17 MB a frame, with nine tenths of
//! their bytes as they were at the close before. Here a copy that is closed
//! often keeps marks ([`crate::safecopy::marks_known`], 64 bits for 256 bytes)
//! of the bytes its newest upload left on the card; a close holds the marks
//! of the title's bytes against them and sends the runs that differ.
//!
//! Whose copies, and why what is kept is what the card holds: as for
//! [`super::unchanged`]. The layer's uploads are the only writers of a
//! buffer object's copy while the object is in its class, uploads are
//! numbered as they are cut, and the marks count only while no other upload
//! was cut since. A run's marks are taken again once it is copied: written
//! meanwhile, the copy goes up whole the next time. They change under the
//! copy's own lock (`Shadow::closing`) alone.
//!
//! **Taken buffers** (`crate::wcheap`, `LARP_TAKEN_TWIN=0` sends them whole). Shaders write
//! those in place, and a close puts the title's bytes back over what they
//! left, so what was last sent does not say what the copy holds, and all of
//! it is due at each close: 8 MB a frame, nineteen twentieths as at the
//! close before. A copy closed often gets a twin in the card's memory that
//! only the layer writes: the marks are of the twin's bytes, changes go up to
//! it, and one copy inside the card puts the twin's bytes over the copy.

use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use larp_core::sync::{Mutex, OnceLock};

use windows::Win32::Graphics::Direct3D12::ID3D12Resource;

/// What is compared, and left out, as one.
const BLOCK: usize = crate::safecopy::MARKED;
/// Marked at a time at most.
const CHUNK: usize = 64 << 10;

/// Marked at a time: a page, or enough for four pages side by side
/// (`LARP_MARKS_PAGES`, [`crate::safecopy::marks_by_pages`]).
fn chunk() -> usize {
    if crate::safecopy::marks_by_pages() { CHUNK } else { 4096 }
}
/// Equal bytes between two runs up to which they go up as one copy.
const GAP: usize = 4096;
/// Smaller objects go up whole.
const LEAST: u64 = 64 << 10;
/// Closes passed over before the first look: an object written once or
/// twice more after its first use keeps nothing.
const FIRST_PASS: u8 = 2;
/// Doublings of the closes passed over after one that changed mostly.
const MOST_MISSES: u8 = 6;

pub(super) fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| super::copy_off_lock() && crate::safecopy::marks_supported() && !std::env::var("LARP_OBJECT_CHANGED").is_ok_and(|v| v.trim() == "0"))
}

static KEPT_BYTES: AtomicU64 = AtomicU64::new(0);
/// Closes compared, their bytes, the bytes sent of them, the runs.
static COUNTS: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];

/// Whether taken buffers have twins.
fn twins() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        // (Two ways the uploads can go that know nothing of a twin.)
        let elsewhere = super::owned_early_enabled() || crate::host::prelude_uploads_on();
        let on = on() && !std::env::var("LARP_TAKEN_TWIN").is_ok_and(|v| v.trim() == "0");
        if on && elsewhere {
            tracing::warn!("LARP_TAKEN_TWIN: not with LARP_OWNED_EARLY or LARP_PRELUDE_UPLOADS, off");
        }
        on && !elsewhere
    })
}

/// What all twins take of the card's memory, at most.
const MOST_TWINS: u64 = 256 << 20;
static TWIN_BYTES: AtomicU64 = AtomicU64::new(0);
/// Closes of taken buffers by their twins, and the bytes reset.
static RESETS: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];

/// What a copy keeps for it.
pub(super) struct Kept(Mutex<State>, OnceLock<Option<Twin>>);

struct Twin(ID3D12Resource, u64);

impl Drop for Twin {
    fn drop(&mut self) {
        TWIN_BYTES.fetch_sub(self.1, Relaxed);
    }
}

impl Twin {
    fn new(len: u64) -> Option<Twin> {
        if TWIN_BYTES.fetch_add(len, Relaxed) + len > MOST_TWINS {
            TWIN_BYTES.fetch_sub(len, Relaxed);
            return None;
        }
        let made = crate::host::host().and_then(|host| host.uav_buffer(crate::hostmem::Pool::Copies, len));
        let Some(buffer) = made else {
            TWIN_BYTES.fetch_sub(len, Relaxed);
            return None;
        };
        crate::host::name(&buffer, || "a taken buffer's twin".to_string());
        Some(Twin(buffer, len))
    }
}

struct State {
    /// Of the bytes on the card once upload `cut` is there (empty: none
    /// kept).
    marks: Vec<u64>,
    cut: u64,
    pass: u8,
    misses: u8,
}

/// How a close goes up.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Close {
    /// Whole, as ever.
    Whole,
    /// These runs of the title's bytes (offset, length), none if nothing
    /// changed.
    Runs(Vec<(usize, usize)>),
}

impl Kept {
    pub(super) const fn new() -> Kept {
        Kept(Mutex::new(State { marks: Vec::new(), cut: 0, pass: FIRST_PASS, misses: 0 }), OnceLock::new())
    }

    /// The copy's twin, if it has one.
    pub(super) fn twin(&self) -> Option<&ID3D12Resource> {
        self.1.get()?.as_ref().map(|t| &t.0)
    }

    /// A close of a copy of `len` bytes whose newest upload is `newest`:
    /// `read` gives the marks of the title's bytes from an offset on (false:
    /// not readable).
    /// The caller sends what comes back and notes it ([`Kept::sent`]).
    fn close(&self, len: usize, newest: u64, mut read: impl FnMut(usize, &mut [u64]) -> bool) -> Close {
        let s = &mut *self.0.lock().unwrap_or_else(|e| e.into_inner());
        if s.pass > 0 {
            s.pass -= 1;
            return Close::Whole;
        }
        let blocks = len.div_ceil(BLOCK);
        let known = s.marks.len() == blocks && s.cut == newest;
        // Whatever comes of this close, the marks count again only once its
        // uploads are noted.
        s.cut = 0;
        if s.marks.len() != blocks {
            KEPT_BYTES.fetch_add(8 * blocks as u64, Relaxed);
            KEPT_BYTES.fetch_sub(8 * s.marks.len() as u64, Relaxed);
            s.marks = vec![0; blocks];
        }
        if !known {
            return if read(0, &mut s.marks) { Close::Runs(vec![(0, len)]) } else { Close::Whole };
        }
        let mut now = [0u64; CHUNK / BLOCK];
        let mut runs: Vec<(usize, usize)> = Vec::new();
        let mut sent = 0;
        for (n, kept) in s.marks.chunks_mut(chunk() / BLOCK).enumerate() {
            let at = n * chunk();
            let now = &mut now[..kept.len()];
            if !read(at, now) {
                return Close::Whole;
            }
            if *now == *kept {
                continue;
            }
            for (i, (now, kept)) in now.iter().zip(kept).enumerate() {
                if now == kept {
                    continue;
                }
                *kept = *now;
                let from = at + i * BLOCK;
                let to = (from + BLOCK).min(len);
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
    /// newest upload still is `cut`): the card will hold what the marks are of.
    pub(super) fn sent(&self, cut: u64) {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).cut = cut;
    }

    /// Whether the marks of `runs` still are those of the title's bytes
    /// ([`Kept::close`]'s `read`), now that they are copied.
    fn still(&self, runs: &[(usize, usize)], mut read: impl FnMut(usize, &mut [u64]) -> bool) -> bool {
        let s = self.0.lock().unwrap_or_else(|e| e.into_inner());
        let mut now = [0u64; CHUNK / BLOCK];
        runs.iter().all(|&(at, len)| {
            let first = at / BLOCK;
            s.marks[first..(at + len).div_ceil(BLOCK)].chunks(chunk() / BLOCK).enumerate().all(|(n, kept)| {
                let now = &mut now[..kept.len()];
                read(first * BLOCK + n * chunk(), now) && now == kept
            })
        })
    }
}

impl Drop for Kept {
    fn drop(&mut self) {
        let s = self.0.get_mut().unwrap_or_else(|e| e.into_inner());
        KEPT_BYTES.fetch_sub(8 * s.marks.len() as u64, Relaxed);
    }
}

/// The marks of the `len` bytes at `start`, from `at` on; a last block in
/// part is marked with zeros behind it.
fn marks(start: usize, len: usize, at: usize, into: &mut [u64]) -> bool {
    let whole = ((len - at) / BLOCK).min(into.len());
    let (blocks, tail) = into.split_at_mut(whole);
    if !crate::safecopy::marks_known((start + at) as *const u8, blocks) {
        return false;
    }
    if tail.is_empty() {
        return true;
    }
    let from = at + whole * BLOCK;
    let mut last = [0u8; BLOCK];
    crate::safecopy::copy_known((start + from) as *const u8, last.as_mut_ptr(), len - from)
        && crate::safecopy::marks_known(last.as_ptr(), tail)
}

/// How the close of `shadow` goes up, its own lock held (`Shadow::closing`).
pub(super) fn close(shadow: &super::Shadow) -> Close {
    if !on() || shadow.len < LEAST || shadow.object_direct.is_some() || shadow.readback.is_some() {
        return Close::Whole;
    }
    let Some(object) = &shadow.uploaded else {
        if !shadow.taken || !twins() {
            return Close::Whole;
        }
        let how = shadow.kept.close(shadow.len as usize, shadow.sent.newest(), |at, into| {
            marks(shadow.start as usize, shadow.len as usize, at, into)
        });
        if how == Close::Whole || shadow.kept.1.get_or_init(|| Twin::new(shadow.len)).is_none() {
            return Close::Whole;
        }
        RESETS[0].fetch_add(1, Relaxed);
        RESETS[1].fetch_add(shadow.len, Relaxed);
        return how;
    };
    if !object.in_class() {
        return Close::Whole;
    }
    let how = shadow.kept.close(object.len, shadow.sent.newest(), |at, into| marks(object.start, object.len, at, into));
    // (Asked after the bytes are read, as `unchanged::same` does.)
    if object.in_class() { how } else { Close::Whole }
}

/// `runs` of `shadow`'s bytes are copied: whether what was copied is what
/// it keeps marks of.
pub(super) fn copied(shadow: &super::Shadow, runs: &[(usize, usize)]) -> bool {
    shadow.kept.still(runs, |at, into| marks(shadow.start as usize, shadow.len as usize, at, into))
}

pub(super) fn line(frames: f64) {
    if !on() {
        return;
    }
    let [closes, bytes, sent, runs] = COUNTS.each_ref().map(|c| c.swap(0, Relaxed) as f64 / frames);
    tracing::info!(
        "buffer objects' closes per frame (LARP_OBJECT_CHANGED): {closes:.1} compared of {:.2} MB, {:.2} MB of them sent in {runs:.0} \
         copies; {:.1} MB of marks kept",
        bytes / 1e6,
        sent / 1e6,
        KEPT_BYTES.load(Relaxed) as f64 / 1e6
    );
    if twins() {
        let [resets, bytes] = RESETS.each_ref().map(|c| c.swap(0, Relaxed) as f64 / frames);
        tracing::info!(
            "taken buffers' closes per frame through twins in the card's memory (LARP_TAKEN_TWIN, among those above): {resets:.1}, \
             {:.2} MB put back by the card; twins {:.0} MB",
            bytes / 1e6,
            TWIN_BYTES.load(Relaxed) as f64 / 1e6
        );
    }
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
            let how = kept.close(len, cuts, |at, into| marks(title.as_ptr() as usize, len, at, into));
            match how {
                Close::Whole => {
                    cuts += 1;
                    whole += 1;
                    card.copy_from_slice(&title);
                }
                Close::Runs(runs) => {
                    parts += usize::from(runs != [(0, len)]);
                    for &(at, n) in &runs {
                        cuts += 1;
                        card[at..at + n].copy_from_slice(&title[at..at + n]);
                    }
                    assert!(kept.still(&runs, |at, into| marks(title.as_ptr() as usize, len, at, into)));
                    // Written after its copy: not noted, so it goes up whole.
                    if let Some(&(at, _)) = runs.first().filter(|_| round % 9 == 0) {
                        title[at] ^= 0x40;
                        assert!(!kept.still(&runs, |at, into| marks(title.as_ptr() as usize, len, at, into)));
                        title[at] ^= 0x40;
                    } else {
                        kept.sent(cuts);
                    }
                }
            }
            assert!(card == title, "round {round}");
        }
        assert!(parts > 300 && whole > 5, "{parts} in parts, {whole} whole");
    }

    #[test]
    fn of_uploads_and_resets_of_one_copy_the_newest_counts() {
        use super::super::{Role::*, sends_that_count};
        let count = |sends: &[(usize, super::super::Role)]| sends_that_count(sends.iter().copied());
        // Changes to the twin always go; one reset a copy, the last.
        assert_eq!(count(&[(1, Twin), (1, Reset), (2, Up), (1, Twin), (1, Reset)]), [true, false, true, true, true]);
        // A whole upload after a reset takes its place, one before it goes.
        assert_eq!(count(&[(1, Up), (1, Reset)]), [false, true]);
        assert_eq!(count(&[(1, Twin), (1, Reset), (1, Up)]), [true, false, true]);
        assert_eq!(count(&[(1, Reset), (1, Up), (1, Reset)]), [false, false, true]);
        // With no reset nothing is left out.
        assert_eq!(count(&[(1, Up), (1, Up), (2, Up)]), [true, true, true]);
    }

    #[test]
    fn a_page_that_cannot_be_read_goes_the_old_way_and_forgets() {
        let len = 100_000;
        let kept = Kept::new();
        let good = |_: usize, into: &mut [u64]| {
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
