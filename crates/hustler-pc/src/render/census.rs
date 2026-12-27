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
}

#[derive(Default)]
struct All {
    rows: HashMap<(&'static str, [usize; 2]), Row>,
    /// Marks of each 256 bytes, by address.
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

/// `from` holds `len` bytes that go to the title's `address`.
///
/// # Safety
/// They are readable.
pub(super) unsafe fn sent(how: &'static str, address: u64, from: usize, len: u64) {
    let Some(&base) = BASE.get() else { return };
    let up = engine::callers(base);
    // SAFETY: the caller's.
    let bytes = unsafe { std::slice::from_raw_parts(from as *const u8, len as usize) };
    let marks: Vec<u64> = bytes
        .chunks(256)
        .map(|c| {
            let mut h = std::hash::DefaultHasher::new();
            h.write(c);
            h.finish()
        })
        .collect();
    let mut all = ALL.lock().unwrap_or_else(PoisonError::into_inner);
    let all = all.get_or_insert_default();
    let row = all.rows.entry((how, [up.first().copied().unwrap_or(0), up.get(1).copied().unwrap_or(0)])).or_default();
    row.times += 1;
    row.bytes += len;
    row.longest = row.longest.max(len);
    match all.had.get(&address).filter(|h| h.len() == marks.len()) {
        Some(had) => {
            let new = had.iter().zip(&marks).filter(|(a, b)| a != b).count() as u64;
            row.new += (new * 256).min(len);
            row.reach += (had.iter().zip(&marks).rposition(|(a, b)| a != b).map_or(0, |i| i as u64 + 1) * 256).min(len);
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
    rows.sort_by_key(|(_, r)| std::cmp::Reverse(r.bytes));
    let kib = |n: u64| n >> 10;
    let lines = rows.iter().take(48).map(|((how, up), r)| {
        format!("CENSUS {how} {:x} {:x} times {} KiB {} new {} first {} reach {} longest {}", up[0], up[1], r.times, kib(r.bytes), kib(r.new), kib(r.first), kib(r.reach), kib(r.longest))
    });
    format!("sent for buffers since the last line:\n{}\n{}", lines.collect::<Vec<_>>().join("\n"), others())
}
