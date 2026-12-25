//! How many of the title's table fills write what a fill before them wrote
//! (`LARP_TABLE_REPEATS=1`, a count only: nothing is reused by it). It says
//! what a table kept by its contents could save, within a frame and from
//! one frame to the next, with and without the constant buffer views, whose
//! addresses the title takes anew for most draws, and without the views of
//! bytes of the fed heap too, the data of single draws: what is left is what
//! belongs to the thing drawn, its textures and lasting buffers.

use std::cell::RefCell;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use larp_core::sync::OnceLock;

use super::{CBV, CLASS_SHIFT, Described, INDEX};

/// Places of the memory of contents, one word each: the hash's upper bits
/// and the frame of its last fill.
const PLACES: usize = 1 << 20;
const FRAME_BITS: u32 = 20;
const FRAMES: u64 = (1 << FRAME_BITS) - 1;
/// Frames between two reports.
const EVERY: u64 = 300;

static FRAME: AtomicU64 = AtomicU64::new(1);
/// By what is compared (whole tables, tables but for their constants, and
/// also but for views of fed bytes; the entries are those compared) and
/// how long ago the same was filled: this frame, the one before, up to 60
/// before, longer or never. Fills, then their entries.
static COUNT: [[[AtomicU64; 2]; 4]; 3] = [const { [const { [const { AtomicU64::new(0) }; 2] }; 4] }; 3];

thread_local! {
    static ENTRIES: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };
}

pub(super) fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("LARP_TABLE_REPEATS").is_ok_and(|v| v.trim() == "1"))
}

fn seen() -> &'static [AtomicU64] {
    static SEEN: OnceLock<Vec<AtomicU64>> = OnceLock::new();
    SEEN.get_or_init(|| (0..3 * PLACES).map(|_| AtomicU64::new(0)).collect())
}

fn mix(h: u64, word: u64) -> u64 {
    let h = (h ^ word).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    h ^ (h >> 29)
}

/// How long ago `hash` was last noted in `places`, which now hold it as of
/// `frame`: 0 this frame, 1 the one before, 2 up to 60 before, 3 longer or
/// never.
fn age(places: &[AtomicU64], hash: u64, frame: u64) -> usize {
    let frame = frame & FRAMES;
    let old = places[hash as usize & (places.len() - 1)].swap(hash & !FRAMES | frame, Relaxed);
    if old & !FRAMES != hash & !FRAMES {
        return 3;
    }
    match frame.wrapping_sub(old) & FRAMES {
        0 => 0,
        1 => 1,
        2..=60 => 2,
        _ => 3,
    }
}

/// The table at `table` has just been filled as `layout` says.
pub(super) fn filled(table: u64, layout: u64) {
    ENTRIES.with_borrow_mut(|entries| {
        entries.clear();
        if super::entries(Described::Transient(layout), entries).is_none() || entries.is_empty() {
            return;
        }
        // The lower bits say the place, the upper ones what is there.
        let mut all = [mix(0, layout); 3];
        let mut of = [0u64; 3];
        for &e in entries.iter() {
            // SAFETY: an entry of the table the title's fill has just
            // written on this thread, 32 bytes at its index.
            let r = unsafe { ((table + u64::from(e & INDEX) * 32) as *const [u64; 4]).read_unaligned() };
            let constants = e >> CLASS_SHIFT & 3 == CBV;
            let bytes = r[0] as u32 == crate::descriptor::VIEW_TAG && r[3] as u32 == crate::descriptor::stage::BYTES;
            for (i, left_out) in [false, constants, constants || bytes].into_iter().enumerate() {
                if !left_out {
                    of[i] += 1;
                    for w in r {
                        all[i] = mix(all[i], w);
                    }
                }
            }
        }
        let (frame, seen) = (FRAME.load(Relaxed), seen());
        for (i, h) in all.into_iter().enumerate() {
            if of[i] == 0 {
                continue;
            }
            let count = &COUNT[i][age(&seen[i * PLACES..][..PLACES], h.rotate_left(20), frame)];
            count[0].fetch_add(1, Relaxed);
            count[1].fetch_add(of[i], Relaxed);
        }
    });
}

/// A frame of the title has ended.
pub(crate) fn frame() {
    if !on() {
        return;
    }
    if FRAME.fetch_add(1, Relaxed) % EVERY != 0 {
        return;
    }
    let per = |i: usize, k: usize| {
        let c: [f64; 2] = std::array::from_fn(|j| COUNT[i][k][j].swap(0, Relaxed) as f64 / EVERY as f64);
        format!("{:.0} ({:.0} entries)", c[0], c[1])
    };
    for (i, what) in ["whole", "but for their constant buffers", "but for constant buffers and fed bytes"].into_iter().enumerate() {
        tracing::info!(
            "table fills a frame that write what one before them wrote (LARP_TABLE_REPEATS), {what}: \
             in the same frame {}, last in the frame before {}, in the 60 before {}, new {}",
            per(i, 0), per(i, 1), per(i, 2), per(i, 3),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contents_are_aged_by_frames_and_told_apart() {
        let places: Vec<AtomicU64> = (0..16).map(|_| AtomicU64::new(0)).collect();
        let (a, b) = (0xabcd_ef01_2345_6780u64, 0x1bcd_ef01_2345_6780u64);
        assert_eq!(age(&places, a, 5), 3);
        assert_eq!(age(&places, a, 5), 0);
        assert_eq!(age(&places, a, 6), 1);
        assert_eq!(age(&places, a, 30), 2);
        assert_eq!(age(&places, a, 300), 3);
        // The same place, other contents.
        assert_eq!(age(&places, b, 300), 3);
        assert_eq!(age(&places, a, 300), 3);
        // Over the counter's end.
        assert_eq!(age(&places, a, FRAMES), 3);
        assert_eq!(age(&places, a, FRAMES + 1), 1);
    }
}
