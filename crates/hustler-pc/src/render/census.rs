//! A test's (`LARP_PC_SENT_CENSUS=1`): which places in the engine's code have bytes of buffers copied to the card, how many, and how many of them are others
//! than what went to the same address before. Slow; for one lap (12/27: 22 MiB a frame are copied, for the engine never says what it wrote).
use std::collections::HashMap;
use std::hash::Hasher;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::{Mutex, OnceLock, PoisonError};

use super::engine;

#[derive(Default)]
struct Row {
    times: u64,
    bytes: u64,
    new: u64,
    /// The first time at this address with these bytes: nothing to compare with.
    first: u64,
    /// Bytes up to the last that is new, summed; and the longest stretch.
    reach: u64,
    longest: u64,
    /// Bytes that went; and those that are new in pieces of 64 bytes.
    went: u64,
    fine: u64,
    /// Bytes that are nought, in pieces of 64; and of contents that went before to some other place.
    nought: u64,
    again: u64,
}

#[derive(Default)]
struct All {
    rows: HashMap<(&'static str, [usize; 5], [u16; 2]), Row>,
    /// Whole contents that went before, wherever.
    seen: std::collections::HashSet<u64>,
    /// Marks of each 64 bytes, by address.
    had: HashMap<u64, Vec<u64>>,
}

pub(super) fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("LARP_PC_SENT_CENSUS").is_ok_and(|v| v.trim() == "1"))
}

static BASE: OnceLock<usize> = OnceLock::new();
static ALL: Mutex<Option<All>> = Mutex::new(None);

pub(super) fn begins(base: usize) {
    _ = BASE.set(base);
}

/// `from` holds `len` bytes for the title's `address`, of which `went` go there.
///
/// # Safety
/// They are readable.
pub(super) unsafe fn sent(how: &'static str, kind: [u16; 2], address: u64, from: usize, len: u64, went: u64) {
    let Some(&base) = BASE.get() else { return };
    let up = engine::callers(base);
    // SAFETY: the caller's.
    let bytes = unsafe { std::slice::from_raw_parts(from as *const u8, len as usize) };
    let marks: Vec<u64> = bytes
        .chunks(64)
        .map(|c| {
            let mut h = std::hash::DefaultHasher::new();
            h.write(c);
            h.finish()
        })
        .collect();
    let nought = bytes.chunks(64).filter(|c| c.iter().all(|b| *b == 0)).map(|c| c.len() as u64).sum::<u64>();
    let whole = marks.iter().fold(len, |h, m| (h ^ m).wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(23));
    let mut all = ALL.lock().unwrap_or_else(PoisonError::into_inner);
    let all = all.get_or_insert_default();
    let row = all.rows.entry((how, std::array::from_fn(|i| up.get(i).copied().unwrap_or(0)), kind)).or_default();
    row.nought += nought;
    if !all.seen.insert(whole) {
        row.again += len;
    }
    row.times += 1;
    row.bytes += len;
    row.longest = row.longest.max(len);
    row.went += went;
    match all.had.get(&address).filter(|h| h.len() == marks.len()) {
        Some(had) => {
            let other = |of: usize| (had.chunks(of).zip(marks.chunks(of)).filter(|(a, b)| a != b).count() * of * 64) as u64;
            row.new += other(4).min(len);
            row.fine += other(1).min(len);
            row.reach += (had.iter().zip(&marks).rposition(|(a, b)| a != b).map_or(0, |i| i as u64 + 1) * 64).min(len);
        }
        None => row.first += len,
    }
    all.had.insert(address, marks);
}

/// Small copies ("the engine is done with"), by where they lie and when they come: in a heap whose frame was not counted yet (the frame's own job brings
/// those bytes again), in one whose frame was, in the lasting data, or elsewhere.
static WHEN: [[std::sync::atomic::AtomicU64; 2]; 4] = [const { [const { std::sync::atomic::AtomicU64::new(0) }; 2] }; 4];

pub(super) fn done_with(when: usize, bytes: usize) {
    WHEN[when][0].fetch_add(1, Relaxed);
    WHEN[when][1].fetch_add(bytes as u64, Relaxed);
}

/// Who says that the card may write into the frames' data: line of ours, 64 KiB of the block, how often.
static WARY: Mutex<std::collections::BTreeMap<(&'static str, u32), std::collections::BTreeMap<usize, u64>>> = Mutex::new(std::collections::BTreeMap::new());

pub(super) fn wary(by: &std::panic::Location<'static>, off: usize, len: usize) {
    let mut all = WARY.lock().unwrap_or_else(PoisonError::into_inner);
    let of = all.entry((by.file().rsplit(['/', '\\']).next().unwrap_or(""), by.line())).or_default();
    (off >> 16..=(off + len.max(1) - 1) >> 16).for_each(|k| *of.entry(k).or_default() += 1);
}

fn others() -> String {
    let w: Vec<String> = WHEN.iter().map(|w| format!("{} ({} KiB)", w[0].swap(0, Relaxed), w[1].swap(0, Relaxed) >> 10)).collect();
    let all = WARY.lock().unwrap_or_else(PoisonError::into_inner);
    let who: Vec<String> = all
        .iter()
        .map(|((file, line), of)| {
            let some: Vec<String> = of.iter().take(30).map(|(k, n)| format!("{}K:{n}", k * 64)).collect();
            format!("{file}:{line} {} x 64 KiB: {}", of.len(), some.join(" "))
        })
        .collect();
    format!("DONE-WITH before the count {}, after it {}, lasting {}, elsewhere {}\nWARY {}", w[0], w[1], w[2], w[3], who.join("\nWARY "))
}

/// What was sent since the last line, the most bytes first.
pub(super) fn line() -> String {
    if !on() {
        return String::new();
    }
    let mut all = ALL.lock().unwrap_or_else(PoisonError::into_inner);
    let Some(all) = all.as_mut() else { return String::new() };
    let mut rows: Vec<_> = std::mem::take(&mut all.rows).into_iter().collect();
    rows.sort_by_key(|(_, r)| std::cmp::Reverse(r.went));
    let kib = |n: u64| n >> 10;
    let lines = rows.iter().take(48).map(|((how, up, kind), r)| {
        format!("CENSUS {how} {:x} {:x} {:x} {:x} {:x} bind {:#x} flags {:#x} times {} KiB {} went {} new {} fine {} first {} reach {} longest {} nought {} again {}", up[0], up[1], up[2], up[3], up[4], kind[0], kind[1], r.times, kib(r.bytes), kib(r.went), kib(r.new), kib(r.fine), kib(r.first), kib(r.reach), kib(r.longest), kib(r.nought), kib(r.again))
    });
    format!("sent for buffers since the last line:\n{}\n{}", lines.collect::<Vec<_>>().join("\n"), others())
}
