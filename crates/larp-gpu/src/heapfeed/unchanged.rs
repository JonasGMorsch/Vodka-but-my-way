//! Of the title's large cache write-backs, only what the card does not hold
//! already goes up (`LARP_HEAP_UNCHANGED=0`: all of it).
//!
//! The title's frame heaps are written back whole once a frame, some ten
//! megabytes each, and a frame's buffer holds mostly the bytes it held the
//! last time it was that frame's turn (on the console the CPU and the card
//! share the memory, so nothing there cares). The feed copied all of it into
//! upload memory and the copy queue all of it into the card.
//!
//! Here a large write-back is held against 64-bit marks
//! ([`crate::safecopy::marks_known`]) of what the last large write-back of the
//! same place sent, one for 256 bytes. Blocks whose mark is the same are left
//! out; runs of others go through [`super::written`]'s ordinary path. Every
//! other announcement forgets the blocks it touches, before its bytes are taken
//! and again once they are queued, so a block counts as held only when nothing
//! else went there since. What the card's own programs write there forgets them
//! too ([`card_wrote`]): the title may announce the very bytes again that it
//! sent before them.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering, fence};

/// What is compared, and left out, as one.
const BLOCK: usize = crate::safecopy::MARKED;
/// Whether anything was ever compared is kept for so many bytes as one: the
/// card's programs write megabytes a frame where nothing ever is.
const REGION: usize = 1 << 20;
/// Marked at a time; what is forgotten meanwhile is noticed for as many.
const CHUNK: usize = 4096;
/// Chunks marked at a time at most (`LARP_MARKS_PAGES`: [`crate::safecopy::marks_by_pages`]).
const TOGETHER: usize = 16;
/// Write-backs from here on are compared; smaller ones differ nearly always.
const LEAST: usize = 256 << 10;

pub(super) fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| crate::safecopy::marks_supported() && !std::env::var("LARP_HEAP_UNCHANGED").is_ok_and(|v| v.trim() == "0"))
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
    /// Per block: the mark of the bytes the card holds; 0: not known.
    marks: Box<[AtomicU64]>,
    /// Per chunk: moved on by each announcement that forgets blocks of it.
    forgotten: Box<[AtomicU32]>,
    /// Per region: whether a write-back there was ever compared. Without, no
    /// mark in it is known.
    regions: Box<[AtomicBool]>,
    /// Write-backs being compared now.
    comparing: Comparing,
}

/// On lines of its own: every announcement reads it, few write it.
#[repr(align(128))]
struct Comparing(AtomicU32);

/// `LARP_FORGET_QUIET` (on; `=0`: always): an announcement moves the counts on only while a
/// write-back is being compared. The counts exist for that comparison alone,
/// and the title's threads passed their lines of memory between them for each
/// small announcement.
fn quiet() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| !std::env::var("LARP_FORGET_QUIET").is_ok_and(|v| v.trim() == "0"))
}

static SENT: OnceLock<Sent> = OnceLock::new();

/// Compared, sent of it, runs sent.
static COUNTS: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];

impl Sent {
    fn new(len: usize) -> Self {
        Self {
            marks: std::iter::repeat_with(|| AtomicU64::new(0)).take(len.div_ceil(BLOCK)).collect(),
            forgotten: std::iter::repeat_with(|| AtomicU32::new(0)).take(len.div_ceil(CHUNK)).collect(),
            regions: std::iter::repeat_with(|| AtomicBool::new(false)).take(len.div_ceil(REGION)).collect(),
            comparing: Comparing(AtomicU32::new(0)),
        }
    }

    /// The blocks `[from, to)` touches (offsets) are not known any more.
    fn forget(&self, from: usize, to: usize) {
        self.forget_as(from, to, quiet());
    }

    fn forget_as(&self, from: usize, to: usize, quiet: bool) {
        if quiet {
            // The title's bytes, written before this, are seen by a
            // comparison that begins after the count is read as none: it
            // counts itself before it reads any (both in the one order of
            // SeqCst). One that ended has its marks seen below.
            fence(Ordering::SeqCst);
            if self.comparing.0.load(Ordering::SeqCst) == 0 {
                for mark in &self.marks[from / BLOCK..to.div_ceil(BLOCK).min(self.marks.len())] {
                    if mark.load(Ordering::Relaxed) != 0 {
                        mark.store(0, Ordering::Release);
                    }
                }
                return;
            }
        }
        // The count first: a write-back that stores marks of these blocks
        // either sees it move, or stored them before the zeros below.
        for forgotten in &self.forgotten[from / CHUNK..to.div_ceil(CHUNK).min(self.forgotten.len())] {
            forgotten.fetch_add(1, Ordering::SeqCst);
        }
        for mark in &self.marks[from / BLOCK..to.div_ceil(BLOCK).min(self.marks.len())] {
            mark.store(0, Ordering::Release);
        }
    }

    /// The parts of `[from, to)` (offsets) in regions that were ever compared.
    fn compared(&self, (from, to): (usize, usize), mut part: impl FnMut(usize, usize)) {
        for r in from / REGION..to.div_ceil(REGION).min(self.regions.len()) {
            if self.regions[r].load(Ordering::SeqCst) {
                part(from.max(r * REGION), to.min((r + 1) * REGION));
            }
        }
    }

    /// Holds `[from, to)` (offsets) against what went up last, `read` giving
    /// the marks of the title's bytes from an offset on (false: a page is not
    /// there), and hands the runs to send to `send`.
    fn changed(
        &self,
        (from, to): (usize, usize),
        gap: usize,
        read: impl FnMut(usize, &mut [u64]) -> bool,
        send: impl FnMut(usize, usize),
    ) {
        self.changed_by((from, to), gap, if crate::safecopy::marks_by_pages() { TOGETHER } else { 1 }, read, send);
    }

    /// [`Self::changed`] with so many chunks marked at a time ([`TOGETHER`] at most).
    fn changed_by(
        &self,
        (from, to): (usize, usize),
        gap: usize,
        together: usize,
        mut read: impl FnMut(usize, &mut [u64]) -> bool,
        mut send: impl FnMut(usize, usize),
    ) {
        struct Done<'a>(&'a AtomicU32);
        impl Drop for Done<'_> {
            fn drop(&mut self) {
                self.0.fetch_sub(1, Ordering::SeqCst);
            }
        }
        self.comparing.0.fetch_add(1, Ordering::SeqCst);
        let _done = Done(&self.comparing.0);
        // Before any byte is read: who finds a region without it wrote there
        // before what this sends.
        for region in &self.regions[from / REGION..to.div_ceil(REGION).min(self.regions.len())] {
            if !region.load(Ordering::Relaxed) {
                region.store(true, Ordering::SeqCst);
            }
        }
        fence(Ordering::SeqCst);
        let mut run: Option<(usize, usize)> = None;
        let mut out = |a: usize, b: usize| match &mut run {
            Some((_, stop)) if a - *stop <= gap => *stop = b,
            _ => {
                if let Some((a, b)) = run.replace((a, b)) {
                    send(a, b);
                }
            }
        };
        // Blocks in part inside the range go up and are never known.
        let (first, last) = (from.next_multiple_of(BLOCK).min(to), (to / BLOCK * BLOCK).max(from));
        if first > last || first == last {
            self.forget(from, to);
            return send(from, to);
        }
        if from < first {
            self.forget(from, first);
            out(from, first);
        }
        let mut group = first;
        let mut now = [0u64; TOGETHER * CHUNK / BLOCK];
        while group < last {
            let start = group / CHUNK;
            let stop = ((start + together) * CHUNK).min(last);
            // The counts of the whole group before any of its bytes are read.
            let mut before = [0u32; TOGETHER];
            for (before, count) in before.iter_mut().zip(&self.forgotten[start..stop.div_ceil(CHUNK)]) {
                *before = count.load(Ordering::SeqCst);
            }
            let whole = read(group, &mut now[..(stop - group) / BLOCK]);
            let mut at = group;
            while at < stop {
                let end = (at / CHUNK * CHUNK + CHUNK).min(stop);
                let marks = &self.marks[at / BLOCK..end / BLOCK];
                let now = &mut now[(at - group) / BLOCK..(end - group) / BLOCK];
                // (A page of the group is not there: only its own blocks are unknown.)
                if !whole && (together == 1 || !read(at, now)) {
                    now.fill(0);
                }
                for (i, (mark, &now)) in marks.iter().zip(now.iter()).enumerate() {
                    if now != 0 && mark.load(Ordering::Relaxed) == now {
                        continue;
                    }
                    mark.store(now, Ordering::Release);
                    out(at + i * BLOCK, at + (i + 1) * BLOCK);
                }
                // Marks stored over blocks another announcement forgot since:
                // not known after all.
                fence(Ordering::SeqCst);
                if self.forgotten[at / CHUNK].load(Ordering::SeqCst) != before[at / CHUNK - start] {
                    for mark in marks {
                        mark.store(0, Ordering::Release);
                    }
                }
                at = end;
            }
            group = stop;
        }
        if last < to {
            self.forget(last, to);
            out(last, to);
        }
        if let Some((a, b)) = run {
            send(a, b);
        }
    }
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
        sent.changed(
            (from - start, to - start),
            gap(),
            |at, marks| crate::safecopy::marks_known((start + at) as *const u8, marks),
            |a, b| {
                count = (count.0 + b - a, count.1 + 1);
                send(start + a, start + b);
            },
        );
        COUNTS[0].fetch_add((to - from) as u64, Ordering::Relaxed);
        COUNTS[1].fetch_add(count.0 as u64, Ordering::Relaxed);
        COUNTS[2].fetch_add(count.1, Ordering::Relaxed);
        return;
    }
    sent.forget(from - start, to - start);
    send(address, end);
    sent.forget(from - start, to - start);
}

/// `ranges` (title addresses) are written on the card, behind all that was
/// sent up to now.
pub(super) fn card_wrote(ranges: &[(usize, usize)], (start, stop): (usize, usize)) {
    let Some(sent) = SENT.get() else { return };
    fence(Ordering::SeqCst);
    for &(from, to) in ranges {
        let (from, to) = (from.max(start), to.min(stop));
        if from >= to {
            continue;
        }
        let whole = to - from;
        sent.compared((from - start, to - start), |from, to| {
            let blocks = &sent.marks[from / BLOCK..to.div_ceil(BLOCK).min(sent.marks.len())];
            let known = blocks.iter().filter(|m| m.load(Ordering::Relaxed) != 0).count();
            if known != 0 && CARD_WROTE[usize::from(whole > 64 << 10)].fetch_add(known as u64, Ordering::Relaxed) == 0 {
                tracing::info!(
                    at = format_args!("{:#x}", start + from),
                    len = to - from,
                    blocks = known,
                    whole,
                    "fed heap: the card wrote over bytes kept as sent; they go up again (said once)"
                );
            }
            sent.forget(from, to);
        });
    }
}

/// Blocks known when the card wrote over them, by views of 64 KB at most and
/// by larger ones, whose shaders may write only some of it.
static CARD_WROTE: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];

pub(super) fn line(frames: f64) {
    if !on() {
        return;
    }
    let [compared, sent, runs] = COUNTS.each_ref().map(|c| c.swap(0, Ordering::Relaxed) as f64 / frames);
    tracing::info!(
        "the title's large write-backs per frame (LARP_HEAP_UNCHANGED): {:.2} MB compared, {:.2} MB of them sent in {runs:.0} \
         copies; written by the card since, blocks so far: {} by views of 64 KB at most, {} by larger ones",
        compared / 1e6,
        sent / 1e6,
        CARD_WROTE[0].load(Ordering::Relaxed),
        CARD_WROTE[1].load(Ordering::Relaxed)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A stand-in for the marks: any hash will do here.
    fn marks(bytes: &[u8], out: &mut [u64]) -> bool {
        use std::hash::{DefaultHasher, Hash, Hasher};
        for (out, block) in out.iter_mut().zip(bytes.chunks(BLOCK)) {
            let mut h = DefaultHasher::new();
            block.hash(&mut h);
            *out = h.finish() | 1;
        }
        true
    }

    fn runs(sent: &Sent, title: &[u8], range: (usize, usize), gap: usize) -> Vec<(usize, usize)> {
        let mut out = Vec::new();
        sent.changed(range, gap, |at, m| marks(&title[at..], m), |a, b| out.push((a, b)));
        out
    }

    /// The title sends the same start values each time, and a program of the
    /// card's writes over some: they go up again.
    #[test]
    fn what_the_card_wrote_over_goes_up_again() {
        let start = 1 << 20;
        let title = vec![3u8; 64 * 1024];
        let sent = SENT.get_or_init(|| Sent::new(title.len()));
        assert_eq!(runs(sent, &title, (0, title.len()), 0), [(0, title.len())]);
        assert_eq!(runs(sent, &title, (0, title.len()), 0), []);
        let range = (start, start + title.len());
        card_wrote(&[(0, 5), (start + 8200, start + 8300), (start + title.len() - 1, start + title.len() + 99)], range);
        assert_eq!(runs(sent, &title, (0, title.len()), 0), [(8192, 8448), (title.len() - BLOCK, title.len())]);
        assert_eq!(runs(sent, &title, (0, title.len()), 0), []);
    }

    #[test]
    fn what_is_forgotten_while_it_is_compared_stays_forgotten() {
        let title = vec![5u8; 16 * 1024];
        for together in [1, TOGETHER] {
            let sent = Sent::new(title.len());
            sent.changed_by(
                (0, title.len()),
                0,
                together,
                |at, m| {
                    if (at..at + m.len() * BLOCK).contains(&4096) {
                        sent.forget(5000, 5001);
                    }
                    marks(&title[at..], m)
                },
                |_, _| {},
            );
            assert_eq!(runs(&sent, &title, (0, title.len()), 0), [(4096, 8192)]);
            assert_eq!(runs(&sent, &title, (0, title.len()), 0), []);
            // A page that is not there: goes up, and again the next time.
            sent.changed((0, title.len()), 0, |_, _| false, |a, b| assert_eq!((a, b), (0, title.len())));
            assert_eq!(runs(&sent, &title, (0, title.len()), 0), [(0, title.len())]);
        }
    }

    /// Many chunks marked at a time say what one after the other says: with
    /// changes, blocks forgotten before, and a page not there.
    #[test]
    fn chunks_marked_together_give_the_same_runs() {
        let mut x = 7u64;
        let mut r = |n: usize| {
            x = x.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            (x >> 33) as usize % n
        };
        let mut title: Vec<u8> = (0..300 * 1024).map(|i| (i * 7 / 3) as u8).collect();
        let sent = [Sent::new(title.len()), Sent::new(title.len())];
        for round in 0..200 {
            let (a, b) = (r(title.len()), r(title.len()));
            let range = if round % 4 == 0 { (0, title.len()) } else { (a.min(b), a.max(b) + 1) };
            for _ in 0..r(5) {
                let at = r(title.len());
                title[at] ^= 1;
            }
            let (forget, missing) = (r(title.len()), r(3 * title.len()) / CHUNK);
            let runs = [(1, &sent[0]), (TOGETHER, &sent[1])].map(|(together, sent)| {
                sent.forget_as(forget, forget + 1, false);
                let mut out = Vec::new();
                sent.changed_by(range, 512, together, |at, m| {
                    let pages = at / CHUNK..(at + m.len() * BLOCK).div_ceil(CHUNK);
                    !pages.contains(&missing) && marks(&title[at..], m)
                }, |a, b| out.push((a, b)));
                out
            });
            assert_eq!(runs[0], runs[1], "round {round}");
        }
        // One more after all of it: nothing is held that did not go up.
        let all = (0, title.len());
        sent[1].changed_by(all, 0, TOGETHER, |at, m| marks(&title[at..], m), |_, _| {});
        assert_eq!(runs(&sent[1], &title, all, 0), []);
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
    fn forgetting_quietly_forgets_the_same() {
        let title = vec![5u8; 16 * 1024];
        let all = (0, title.len());
        for quiet in [false, true] {
            let sent = Sent::new(title.len());
            // While it is compared: noticed by the count.
            sent.changed(
                all,
                0,
                |at, m| {
                    if (at..at + m.len() * BLOCK).contains(&4096) {
                        sent.forget_as(5000, 5001, quiet);
                    }
                    marks(&title[at..], m)
                },
                |_, _| {},
            );
            assert_eq!(runs(&sent, &title, all, 0), [(4096, 8192)]);
            // After it: the marks alone.
            sent.forget_as(1000, 1100, quiet);
            assert_eq!(runs(&sent, &title, all, 0), [(768, 1280)]);
            assert_eq!(runs(&sent, &title, all, 0), []);
            assert_eq!(sent.comparing.0.load(Ordering::SeqCst), 0);
        }
    }

    /// Time to forget a small announcement, 12 threads side by side.
    #[test]
    #[ignore = "a measurement"]
    fn forget_time() {
        for quiet in [false, true, false, true] {
            let sent = Sent::new(64 << 20);
            let ns = std::thread::scope(|scope| {
                let runs: Vec<_> = (0..12u64)
                    .map(|t| {
                        let sent = &sent;
                        scope.spawn(move || {
                            let mut x = t + 1;
                            let at = std::time::Instant::now();
                            for _ in 0..1_000_000 {
                                x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                                let from = (x >> 33) as usize % (4 << 20);
                                sent.forget_as(from, from + 256, quiet);
                            }
                            at.elapsed().as_nanos() as f64 / 1e6
                        })
                    })
                    .collect();
                runs.into_iter().map(|r| r.join().unwrap()).sum::<f64>() / 12.0
            });
            println!("quiet {quiet}: {ns:.1} ns a forget");
        }
    }

    /// Only where write-backs were compared are marks looked at, and there all.
    #[test]
    fn only_regions_ever_compared_are_looked_at() {
        let title = vec![3u8; 3 * REGION];
        let sent = Sent::new(title.len());
        let parts = |a, b| {
            let mut out = Vec::new();
            sent.compared((a, b), |a, b| out.push((a, b)));
            out
        };
        assert_eq!(parts(0, title.len()), []);
        runs(&sent, &title, (2 * REGION - 4096, 2 * REGION + 4096), 0);
        assert_eq!(parts(100, title.len()), [(REGION, 2 * REGION), (2 * REGION, 3 * REGION)]);
        assert_eq!(parts(2 * REGION + 10, 2 * REGION + 20), [(2 * REGION + 10, 2 * REGION + 20)]);
        assert_eq!(parts(100, REGION), []);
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
