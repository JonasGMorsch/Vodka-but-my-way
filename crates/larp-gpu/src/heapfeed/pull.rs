//! The card takes the title's bytes itself (`LARP_HEAP_PULL`).
//!
//! The feed took each announced range from title memory into upload memory
//! on the announcing thread, under a shard's lock, and the copy queue took it
//! from there: two trips for bytes most of which are read once. The title's
//! heap is ordinary memory of this process, and Windows opens such memory as
//! a heap (`OpenExistingHeapFromAddress1`), so the copy queue can read it
//! where it lies. An announcement then only marks [`LINE`]s of 64 bytes, and
//! a submission's drain turns the marks into copies.
//!
//! The bytes are read when the copy runs, not when they were announced. That
//! is nearer to the console, where the card reads the very memory: the title
//! keeps a range as it is until the work that reads it has ended, and the
//! layer tells it so only once that work, its copies ahead of it, has run.
//! A range written again before that is one the console's card could have
//! read either way too.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed, Ordering::SeqCst};

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_SAMPLE_DESC;
use windows::core::Interface;

/// Bytes a mark stands for.
const LINE: usize = 64;
/// Bytes a word of marks stands for.
const WORD: usize = LINE * 64;
/// What a heap opened over memory begins at and is a multiple of.
const PLACE: usize = 64 << 10;

/// Marks of a heap's lines, and of the words that have any.
struct Marks {
    lines: Box<[AtomicU64]>,
    words: Box<[AtomicU64]>,
}

/// The bits `[from, to)` of a word, `from < to <= 64`.
#[inline]
fn bits(from: usize, to: usize) -> u64 {
    (u64::MAX << from) & (u64::MAX >> (64 - to))
}

impl Marks {
    fn new(len: usize) -> Self {
        let words = len.div_ceil(WORD);
        let zeros = |n: usize| std::iter::repeat_with(|| AtomicU64::new(0)).take(n).collect();
        Self { lines: zeros(words), words: zeros(words.div_ceil(64)) }
    }

    /// Marks bytes `[from, to)`, offsets in the heap. Each step is a locked
    /// one, so the title's bytes are written before a drain can see the mark.
    #[inline]
    fn mark(&self, from: usize, to: usize) {
        if from >= to {
            return;
        }
        let (first, last) = (from / LINE, (to - 1) / LINE);
        for word in first / 64..=last / 64 {
            let a = first.max(word * 64) - word * 64;
            let b = (last + 1).min(word * 64 + 64) - word * 64;
            let now = bits(a, b);
            // (A word with marks is known as one already, unless a drain is
            // at it: that one took the word's mark first, and this sets it
            // again, for the next.)
            self.lines[word].fetch_or(now, SeqCst);
            // One such word covers much of the heap, for all of the title's
            // threads, and mostly knows of this one: then it is only read. A
            // drain takes it before the lines, all in one order: seen as
            // marked before the drain took it, the lines above are its too.
            let (words, bit) = (&self.words[word / 64], 1 << (word % 64));
            if words.load(SeqCst) & bit == 0 {
                words.fetch_or(bit, SeqCst);
            }
        }
    }

    /// Takes the marks as runs of bytes, in order, those at most `gap` apart
    /// as one.
    fn take(&self, gap: usize, out: &mut Vec<(usize, usize)>) {
        for (i, some) in self.words.iter().enumerate() {
            if some.load(Relaxed) == 0 {
                continue;
            }
            let mut some = some.swap(0, SeqCst);
            while some != 0 {
                let word = i * 64 + some.trailing_zeros() as usize;
                some &= some - 1;
                let mut marks = self.lines[word].swap(0, SeqCst);
                while marks != 0 {
                    let a = marks.trailing_zeros() as usize;
                    let b = a + (marks >> a).trailing_ones() as usize;
                    let (from, to) = (word * WORD + a * LINE, word * WORD + b * LINE);
                    match out.last_mut() {
                        Some(last) if from - last.1 <= gap => last.1 = to,
                        _ => out.push((from, to)),
                    }
                    if b == 64 {
                        break;
                    }
                    marks &= u64::MAX << b;
                }
            }
        }
    }
}

/// More views than this are not opened one by one.
const VIEWS: usize = 512;

pub(super) struct Source {
    /// Title memory of the heap as buffers the copy queue reads: where each
    /// ends in the heap, in order. Windows opens one view of a section at a
    /// time, and the title's heap is one or more.
    views: Vec<(usize, ID3D12Resource)>,
    start: usize,
    len: usize,
    marks: Marks,
}

static SOURCE: OnceLock<Option<Source>> = OnceLock::new();

/// `LARP_HEAP_PULL`: 0 off, 1 (as it is) the card takes what is announced; 2 also what
/// a large write-back leaves as it was ([`super::unchanged`]): the look for
/// that costs the title's threads more than the copy costs the card.
fn asked() -> u8 {
    static ON: OnceLock<u8> = OnceLock::new();
    *ON.get_or_init(|| {
        if cfg!(feature = "diagnostics") {
            return 0;
        }
        std::env::var("LARP_HEAP_PULL").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(1)
    })
}

/// Whether every announcement is marked, with no look at what it changed.
#[inline]
pub(super) fn takes_all() -> bool {
    asked() == 2 && matches!(SOURCE.get(), Some(Some(_)))
}

/// Opens the title's heap `[start, start + len)`, before its range is known
/// to those who announce.
pub(super) fn open(start: usize, len: usize) {
    if asked() == 0 {
        return;
    }
    SOURCE.get_or_init(|| {
        let opened = views(start, len);
        match &opened {
            Ok(views) => {
                tracing::info!(views = views.len(), "the title's graphics heap is read by the copy queue where it lies (LARP_HEAP_PULL)")
            }
            Err(e) => tracing::warn!("the title's graphics heap cannot be read where it lies (LARP_HEAP_PULL): {e}"),
        }
        Some(Source { views: opened.ok()?, start, len, marks: Marks::new(len) })
    });
}

/// The heap's memory by the views it is made of.
fn views(start: usize, len: usize) -> Result<Vec<(usize, ID3D12Resource)>, String> {
    use windows_sys::Win32::System::Memory::{MEM_COMMIT, MEMORY_BASIC_INFORMATION, VirtualQuery};
    // Where each view begins in the heap.
    let (mut edges, mut at, mut last) = (Vec::new(), start, 0);
    while at < start + len {
        // SAFETY: plain data, filled by the call.
        let mut info: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
        // SAFETY: asks about an address.
        let told = unsafe { VirtualQuery(at as *const _, &mut info, size_of::<MEMORY_BASIC_INFORMATION>()) };
        if told == 0 || info.State != MEM_COMMIT {
            return Err(format!("not committed at {at:#x}"));
        }
        if info.AllocationBase as usize != last {
            last = info.AllocationBase as usize;
            edges.push(at - start);
        }
        at = info.BaseAddress as usize + info.RegionSize;
    }
    if edges.len() > VIEWS {
        return Err(format!("{} views", edges.len()));
    }
    edges.push(len);
    edges.windows(2).map(|e| Ok((e[1], buffer(start + e[0], e[1] - e[0])?))).collect()
}

fn buffer(start: usize, len: usize) -> Result<ID3D12Resource, String> {
    if !start.is_multiple_of(PLACE) || !len.is_multiple_of(PLACE) || len == 0 {
        return Err(format!("{start:#x}+{len:#x} is not on 64 KB"));
    }
    let host = crate::host::host().ok_or("no device")?;
    let device: ID3D12Device13 = host.device.cast().map_err(|e| format!("no such call in this runtime ({e})"))?;
    let desc = D3D12_RESOURCE_DESC {
        Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
        Width: len as u64,
        Height: 1,
        DepthOrArraySize: 1,
        MipLevels: 1,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
        Flags: D3D12_RESOURCE_FLAG_ALLOW_CROSS_ADAPTER,
        ..Default::default()
    };
    let mut made: Option<ID3D12Resource> = None;
    // SAFETY: the title's heap, committed for as long as the title runs; a
    // description of a buffer over all of it.
    unsafe {
        let heap: ID3D12Heap = device.OpenExistingHeapFromAddress1(start as *const _, len).map_err(|e| format!("not opened ({e})"))?;
        device
            .CreatePlacedResource(&heap, 0, &desc, D3D12_RESOURCE_STATE_COMMON, None, &mut made)
            .map_err(|e| format!("no buffer on it ({e})"))?;
    }
    made.ok_or_else(|| "no buffer on it".into())
}

/// Whether the bytes `[address, end)` are the card's to take: they are
/// marked, and the next drain copies them ([`take`]).
#[inline]
pub(super) fn announced(address: usize, end: usize) -> bool {
    let Some(Some(source)) = SOURCE.get() else { return false };
    let stop = source.start + source.len;
    let (from, to) = (address.max(source.start), end.min(stop));
    if from < to {
        source.marks.mark(from - source.start, to - source.start);
    }
    true
}

/// The runs marked since the last drain, as offsets in the heap, without the
/// card's own ranges (`cards`, title addresses): and what they are read
/// from ([`Source::parts`]).
pub(super) fn take(gap: usize, cards: &[(usize, usize)], runs: &mut Vec<(usize, usize)>) -> Option<&'static Source> {
    let source = SOURCE.get()?.as_ref()?;
    source.marks.take(gap, runs);
    cut(source.start, cards, runs);
    // (The last line can end past the heap.)
    if let Some(last) = runs.last_mut() {
        last.1 = last.1.min(source.len);
    }
    (!runs.is_empty()).then_some(source)
}

impl Source {
    /// `runs` cut where one view ends and the next begins: each part's
    /// offset in the heap, the buffer it is read from, the offset there,
    /// and its length.
    pub(super) fn parts<'a>(&'a self, runs: &[(usize, usize)], mut each: impl FnMut(usize, &'a ID3D12Resource, usize, usize)) {
        split(self.views.len(), |i| self.views[i].0, runs, |view, at, offset, len| each(at, &self.views[view].1, offset, len));
    }
}

/// `runs` (in order) by the views they lie in, `end(i)` the end of the
/// `i`th: view, offset in the heap, offset in the view, length.
fn split(views: usize, end: impl Fn(usize) -> usize, runs: &[(usize, usize)], mut each: impl FnMut(usize, usize, usize, usize)) {
    let mut view = 0;
    for &(mut a, b) in runs {
        while a < b {
            while view + 1 < views && end(view) <= a {
                view += 1;
            }
            let begins = if view == 0 { 0 } else { end(view - 1) };
            let to = if view + 1 < views { b.min(end(view)) } else { b };
            each(view, a, a - begins, to - a);
            a = to;
        }
    }
}

fn cut(start: usize, cards: &[(usize, usize)], runs: &mut Vec<(usize, usize)>) {
    let meets = |&(a, b): &(usize, usize)| cards.iter().any(|&(c, d)| c < start + b && d > start + a);
    if cards.is_empty() || !runs.iter().any(meets) {
        return;
    }
    let whole = std::mem::take(runs);
    for (a, b) in whole {
        runs.extend(super::outside(start + a, start + b, cards).into_iter().map(|(a, b)| (a - start, b - start)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_come_back_as_the_lines_they_touch() {
        let marks = Marks::new(3 * WORD + 100);
        let mut out = Vec::new();
        marks.take(0, &mut out);
        assert!(out.is_empty());
        marks.mark(5, 5);
        marks.mark(10, 11);
        marks.mark(127, 129);
        marks.mark(WORD - 1, WORD + 1);
        marks.mark(2 * WORD, 3 * WORD);
        marks.take(0, &mut out);
        assert_eq!(out, [(0, 192), (WORD - 64, WORD + 64), (2 * WORD, 3 * WORD)]);
        out.clear();
        marks.take(0, &mut out);
        assert!(out.is_empty(), "taken once");
        // As one across what lies between, up to the gap.
        marks.mark(0, 1);
        marks.mark(192, 193);
        marks.mark(WORD, WORD + 1);
        marks.take(128, &mut out);
        assert_eq!(out, [(0, 256), (WORD, WORD + 64)]);
    }

    #[test]
    fn no_mark_is_lost_between_threads_that_mark_and_one_that_takes() {
        let marks = Marks::new(64 * WORD);
        let left = std::sync::atomic::AtomicUsize::new(4);
        let seen: Vec<AtomicU64> = (0..64 * 64).map(|_| AtomicU64::new(0)).collect();
        // Each line's number of the newest writing; a taker must see the last.
        let written: Vec<AtomicU64> = (0..64 * 64).map(|_| AtomicU64::new(0)).collect();
        std::thread::scope(|s| {
            for t in 0..4usize {
                let (marks, left, written) = (&marks, &left, &written);
                s.spawn(move || {
                    let mut x = 0x9E37u64 + t as u64;
                    for _ in 0..200_000 {
                        x = x.wrapping_mul(0x5851_F42D_4C95_7F2D).wrapping_add(0x1405_7B7E_F767_814F);
                        let line = (x >> 40) as usize % (64 * 64);
                        written[line].fetch_add(1, Relaxed);
                        marks.mark(line * LINE, line * LINE + 1);
                    }
                    left.fetch_sub(1, SeqCst);
                });
            }
            let mut out = Vec::new();
            loop {
                let last = left.load(std::sync::atomic::Ordering::Acquire) == 0;
                out.clear();
                marks.take(0, &mut out);
                for &(a, b) in &out {
                    for line in a / LINE..b / LINE {
                        seen[line].store(written[line].load(Relaxed), Relaxed);
                    }
                }
                if last {
                    break;
                }
            }
        });
        for (s, w) in seen.iter().zip(&written) {
            assert_eq!(s.load(Relaxed), w.load(Relaxed));
        }
    }

    #[test]
    fn runs_are_cut_where_a_view_ends() {
        let ends = [100, 200, 400];
        let mut out = Vec::new();
        split(3, |i| ends[i], &[(10, 20), (90, 210), (300, 400)], |view, at, offset, len| out.push((view, at, offset, len)));
        assert_eq!(out, [(0, 10, 10, 10), (0, 90, 90, 10), (1, 100, 0, 100), (2, 200, 0, 10), (2, 300, 100, 100)]);
    }

    #[test]
    fn the_cards_own_ranges_are_cut_out() {
        let mut runs = vec![(0, 100), (200, 300), (400, 500)];
        cut(1000, &[(1250, 1260), (1390, 1600)], &mut runs);
        assert_eq!(runs, [(0, 100), (200, 250), (260, 300)]);
    }
}
