//! The title's async compute beside eight recording threads (`LARP_SUBRENDER_ASYNC=<contexts>`, off without it; `subrender.rs` puts it in place).
//!
//! Each recording thread of the title's has two contexts, one for the graphics queue and one for async compute, and there are places for twelve in all: the
//! render thread's and five threads' two each. With eight threads its async compute was turned off therefore. But a thread only hands its second context to
//! the task it runs, as an argument that may be null, and few tasks do anything with it. So here some contexts are lent to the tasks that want one.
//!
//! Which do is known beforehand (`LARP_SUBRENDER_ASYNC_PHASES`, by [`key`]): some look at an answer another task got and stored, so that nobody can be told no when they
//! come. `LARP_SUBRENDER_ASYNC=watch` beside the title's own five threads finds them out: whoever asks the title's function whether a feature may go to async compute
//! ([`asks`]) and is told yes, or sends something there.
//!
//! The async segments go to the card strictly in the tasks' order: every task reports the end of its own, an empty one too, and the queue stops at the first that did
//! not. A task without a context therefore reports nothing in its place ([`reports_nothing`]); without that the graphics queue waited for good in the first frame.
use std::cell::Cell;
use std::sync::atomic::{AtomicU32, AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::sync::{Condvar, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::{Duration, Instant};

/// Longer nobody waits for one without a word in the log: tasks may wait for each other, and one of them would have it.
const PATIENCE: Duration = Duration::from_secs(4);
/// The title's places for contexts.
const PLACES: usize = 12;

const MAKE: usize = 0x059_189E0;
const FREE: usize = 0x247_5530;
const ASK: usize = 0x522_DDA0;
/// The queue of the async segments (its address is here), which has an entry of 32 bytes for each of 64 orders in a row ([`ENTRY`]): the order in the low half of
/// the first eight bytes, then a mark, 0 as long as nobody came, then the batch the queue is at if it waits here (0xFF: none); the lists behind it.
const QUEUE: usize = 0x75E_7088;
const ENTRY: usize = 0x537_8C70;
/// The queue goes on from this order, with this batch.
const GOES_ON: usize = 0x4FD_FD70;
/// The mark for "that was all".
const ALL: u64 = 0x3_0000_0000;
/// A task's order.
const ORDER: usize = 0x2C;
/// Where the title makes a recording thread's second context, and where it lets go of it.
const MAKES: (usize, [u8; 5]) = (0x43C_39A3, [0xE8, 0x38, 0x50, 0x55, 0x01]);
const FREES: (usize, [u8; 5]) = (0x43C_3212, [0xE8, 0x19, 0x23, 0x0B, 0xFE]);
/// `push rsi; sub rsp, 0x20`.
const ASK_BEGINS: [u8; 5] = [0x56, 0x48, 0x83, 0xEC, 0x20];

static BASE: AtomicUsize = AtomicUsize::new(0);
static MOST: AtomicUsize = AtomicUsize::new(0);
static ASKS: AtomicUsize = AtomicUsize::new(0);
/// By [`key`]: what was seen of it (the features it asked for, 1 << 31: it sent something).
static SEEN: [AtomicU32; 256] = [const { AtomicU32::new(0) }; 256];
/// Lent, waited for, microseconds of that, went without after all.
static COUNTS: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];

/// A phase, or a part of one that was cut.
pub(crate) fn key(phase: u32, light: u8, p11: u8) -> usize {
    match (light, p11) {
        (0, 0) => phase as usize % 200,
        (0, p) => 220 + p as usize % 16,
        (l, _) => 200 + l as usize % 16,
    }
}

fn wants() -> &'static [bool; 256] {
    static WANTS: OnceLock<[bool; 256]> = OnceLock::new();
    WANTS.get_or_init(|| {
        let mut all = [false; 256];
        let said = std::env::var("LARP_SUBRENDER_ASYNC_PHASES").unwrap_or_default();
        said.split([',', '+']).filter_map(|n| n.trim().parse::<usize>().ok()).for_each(|n| all[n % 256] = true);
        all
    })
}

/// The tasks are only looked at.
pub(crate) fn watches() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("LARP_SUBRENDER_ASYNC").is_ok_and(|v| v.trim() == "watch"))
}

struct Pool {
    all: Vec<usize>,
    free: Vec<usize>,
    /// The orders of the tasks that wait for one.
    waiting: Vec<u32>,
}

impl Pool {
    /// One for the task of this order, if there is one and none of those that wait comes before it.
    fn one_for(&mut self, order: u32) -> Option<usize> {
        if self.waiting.iter().any(|&w| (w.wrapping_sub(order) as i32) < 0) {
            return None;
        }
        self.free.pop()
    }
}

static POOL: Mutex<Pool> = Mutex::new(Pool { all: Vec::new(), free: Vec::new(), waiting: Vec::new() });
static BACK: Condvar = Condvar::new();

thread_local! {
    static HELD: Cell<usize> = const { Cell::new(0) };
    static ASKED: Cell<u32> = const { Cell::new(0) };
}

fn pool() -> MutexGuard<'static, Pool> {
    POOL.lock().unwrap_or_else(PoisonError::into_inner)
}

/// How many contexts are lent beside `threads` recording threads.
pub(crate) fn wanted(threads: usize) -> usize {
    static ASKED_FOR: OnceLock<usize> = OnceLock::new();
    let asked = *ASKED_FOR.get_or_init(|| std::env::var("LARP_SUBRENDER_ASYNC").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(0));
    asked.min(PLACES.saturating_sub(1 + threads))
}

pub(crate) fn on() -> bool {
    MOST.load(Relaxed) != 0
}

/// In place of the title's making of a thread's second context: the first ones are made, later threads are given the first again (nobody uses what they hold).
extern "system" fn makes(desc: usize) -> usize {
    let mut p = pool();
    if p.all.len() >= MOST.load(Relaxed) {
        return p.all[0];
    }
    // SAFETY: the title's own function, called as it calls it, on the same thread.
    let make: extern "system" fn(usize) -> usize = unsafe { std::mem::transmute(BASE.load(Relaxed) + MAKE) };
    let context = make(desc);
    if context != 0 {
        p.all.push(context);
        p.free.push(context);
    }
    context
}

/// And of its letting go of them: each goes once.
extern "system" fn frees(context: usize) {
    let mut p = pool();
    if let Some(at) = p.all.iter().position(|&c| c == context) {
        p.all.swap_remove(at);
        p.free.retain(|&c| c != context);
        // SAFETY: as above.
        let free: extern "system" fn(usize) = unsafe { std::mem::transmute(BASE.load(Relaxed) + FREE) };
        free(context);
    }
}

/// Features that stay on the graphics queue (`LARP_SUBRENDER_ASYNC_NOT=<hex>`): those of the phases `subrender.rs` cuts into parts, which would send their
/// async work from two contexts where the title counts on one.
fn never() -> u32 {
    static NEVER: OnceLock<u32> = OnceLock::new();
    *NEVER.get_or_init(|| std::env::var("LARP_SUBRENDER_ASYNC_NOT").ok().and_then(|v| u32::from_str_radix(v.trim().trim_start_matches("0x"), 16).ok()).unwrap_or(0))
}

/// The title asks whether these features go to async compute.
extern "system" fn asks(features: u32) -> u8 {
    // SAFETY: the address the detour stored, of the function's moved start.
    let original: extern "system" fn(u32) -> u8 = unsafe { std::mem::transmute(ASKS.load(Relaxed)) };
    let says = if features & never() != 0 { 0 } else { original(features) };
    if says & 1 != 0 {
        ASKED.set(ASKED.get() | features);
    }
    says
}

/// A task begins.
pub(crate) fn begins() {
    ASKED.set(0);
    hustler_pc::direct::sent_async();
}

/// And is over.
pub(crate) fn ends(key: usize) {
    let sent = hustler_pc::direct::sent_async();
    let now = ASKED.get() | if sent != 0 { 1 << 31 } else { 0 };
    let was = SEEN[key % 256].fetch_or(now, Relaxed);
    if was | now != was {
        tracing::info!("recording threads: task {key} has to do with async compute: features {:#x}, {sent} commands; lent one: {}", ASKED.get(), HELD.get() != 0);
    }
}

/// Whether the queue of the async segments has come so far that this order has its entry. (A task whose order has not waits in the middle of its work, where it must not
/// have a context another one needs that comes before it.)
fn in_reach(order: u32) -> bool {
    let base = BASE.load(Relaxed);
    // SAFETY: the title's queue, whose entries lie in it from 0x30 on; an order is one word, written whole.
    unsafe {
        let queue = ((base + QUEUE) as *const usize).read();
        queue == 0 || ((queue + 0x30 + (order as usize % 64) * 32) as *const AtomicU32).as_ref().is_some_and(|o| o.load(Relaxed) == order)
    }
}

/// A context for this task, or 0 if it wants none.
pub(crate) fn takes(key: usize, order: u32) -> usize {
    if !wants()[key % 256] {
        return 0;
    }
    let mut p = pool();
    let mut one = in_reach(order).then(|| p.one_for(order)).flatten();
    if one.is_none() {
        let since = Instant::now();
        let mut listed = false;
        while one.is_none() && since.elapsed() < PATIENCE {
            // (Nobody says when the queue goes on: that is looked at.)
            let reach = in_reach(order);
            if reach && !listed {
                p.waiting.push(order);
                listed = true;
            }
            p = BACK.wait_timeout(p, if reach { PATIENCE.saturating_sub(since.elapsed()) } else { Duration::from_micros(100) }).unwrap_or_else(PoisonError::into_inner).0;
            one = in_reach(order).then(|| p.one_for(order)).flatten();
        }
        p.waiting.retain(|&w| w != order);
        // (Another one may be free, for the next.)
        BACK.notify_all();
        COUNTS[1].fetch_add(1, Relaxed);
        COUNTS[2].fetch_add(since.elapsed().as_micros() as u64, Relaxed);
    }
    drop(p);
    let Some(context) = one else {
        COUNTS[3].fetch_add(1, Relaxed);
        tracing::error!("recording threads: no async context came free for task {key}");
        return 0;
    };
    HELD.set(context);
    if COUNTS[0].fetch_add(1, Relaxed) % 20_000 == 19_999 {
        tracing::info!("{}", line());
    }
    context
}

/// # Safety
/// `task` is one the title has just handed to a recording thread.
pub(crate) unsafe fn order_of(task: usize) -> u32 {
    // SAFETY: the caller's.
    unsafe { ((task + ORDER) as *const u32).read() }
}

/// A task without an async context has nothing for that queue: it says so, as the end of an empty segment would (`title+0x10e170`, without its list).
/// Only once the task is over: until then its graphics work may hang a signal on the same entry (`title+0x4e39eb0`), and would wait for good for one the queue has
/// passed.
pub(crate) fn reports_nothing(order: u32) {
    let base = BASE.load(Relaxed);
    // SAFETY: the title's queue and its own two functions, called as it calls them.
    unsafe {
        let queue = ((base + QUEUE) as *const usize).read();
        if queue == 0 {
            return;
        }
        let entry: extern "system" fn(usize, u32) -> usize = std::mem::transmute(base + ENTRY);
        if let Some(batch) = marks(entry(queue, order) as *mut u128) {
            let goes_on: extern "system" fn(usize, u32, u32) = std::mem::transmute(base + GOES_ON);
            goes_on(queue, order, batch);
        }
    }
}

/// Marks an entry nobody came to so far. If the queue waits at it already: the batch it is at.
///
/// # Safety
/// An entry of such a queue.
#[target_feature(enable = "cmpxchg16b")]
unsafe fn marks(entry: *mut u128) -> Option<u32> {
    use std::sync::atomic::Ordering::{Acquire, SeqCst};
    // SAFETY: the caller's; it is on 16 bytes, for the title does the same with it.
    unsafe {
        let mut was = std::arch::x86_64::cmpxchg16b(entry, 0, 0, SeqCst, Acquire);
        loop {
            if (was as u64 >> 32) as u8 != 0 {
                return Some((was as u64 >> 40) as u8 as u32);
            }
            let now = std::arch::x86_64::cmpxchg16b(entry, was, was | u128::from(ALL), SeqCst, Acquire);
            if now == was {
                return None;
            }
            was = now;
        }
    }
}

pub(crate) fn gives() {
    let context = HELD.replace(0);
    if context != 0 {
        pool().free.push(context);
        BACK.notify_all();
    }
}

/// For the log.
pub(crate) fn line() -> String {
    let n = |i: usize| COUNTS[i].load(Relaxed);
    format!("async contexts: {} of {} lent {} times, waited for {} times ({} ms), {} tasks went without after all", pool().all.len(), MOST.load(Relaxed), n(0), n(1), n(2) / 1000, n(3))
}

/// # Safety
/// `base` is the mapped image of retail 1.0.2.1, and none of its code has run.
pub(crate) unsafe fn watch(base: usize) -> Result<(), String> {
    // SAFETY: the caller's; the bytes that are replaced are compared.
    unsafe { larp_loader::detour(base + ASK, &ASK_BEGINS, &[], asks as *const () as usize, &ASKS) }.map_err(|e| format!("the question for async compute: {e}"))
}

/// # Safety
/// `base` is the mapped image of retail 1.0.2.1, and none of its code has run.
pub(crate) unsafe fn install(base: usize, contexts: usize) -> Result<(), String> {
    BASE.store(base, Relaxed);
    let err = |what: &'static str| move |e: larp_loader::DetourError| format!("{what}: {e}");
    // SAFETY: the caller's; every call compares the bytes it replaces.
    unsafe {
        watch(base)?;
        larp_loader::call_site(base + MAKES.0, &MAKES.1, makes as *const () as usize).map_err(err("the making of second contexts"))?;
        larp_loader::call_site(base + FREES.0, &FREES.1, frees as *const () as usize).map_err(err("the freeing of second contexts"))?;
    }
    MOST.store(contexts, Relaxed);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn who_comes_first_gets_the_context() {
        let mut p = Pool { all: vec![1], free: vec![1], waiting: vec![70, 66] };
        assert_eq!(p.one_for(70), None);
        assert_eq!(p.one_for(67), None);
        assert_eq!(p.one_for(66), Some(1));
        assert_eq!(p.one_for(66), None, "none is left");
        let mut p = Pool { all: vec![1], free: vec![1], waiting: vec![2, u32::MAX - 1] };
        assert_eq!(p.one_for(2), None, "orders go round");
        assert_eq!(p.one_for(u32::MAX - 1), Some(1));
    }

    #[repr(align(16))]
    struct Entry(u128);

    #[test]
    fn an_entry_is_marked_once_and_a_waiting_queue_is_sent_on() {
        if !std::arch::is_x86_feature_detected!("cmpxchg16b") {
            return;
        }
        let list = 0x1234_5678_u128 << 64;
        let mut e = Entry(list | 0xFF00_0000_0457);
        // SAFETY: an entry of ours, on 16 bytes.
        unsafe {
            assert_eq!(marks(&mut e.0), None);
            assert_eq!(e.0, list | 0xFF03_0000_0457, "the mark, and nothing else");
            let mut waited_for = Entry(0x0701_0000_0458);
            assert_eq!(marks(&mut waited_for.0), Some(7));
            assert_eq!(waited_for.0, 0x0701_0000_0458, "left to the queue");
            let mut without_batch = Entry(0xFF01_0000_0459);
            assert_eq!(marks(&mut without_batch.0), Some(0xFF));
        }
    }
}
