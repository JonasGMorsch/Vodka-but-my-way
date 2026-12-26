//! The jobs the title's main thread ends up waiting for go first
//! (`LARP_JOB_ORDER=<percent>`; 0, off, by default).
//!
//! The title's queues hand out jobs of one priority in the order they were
//! put, and some 3,600 of a frame's 6,200 have the same one. A job on the
//! chain behind a wait of the main thread stands in line with those nobody
//! waits for: 3.4 ms of a frame of 30 on two drives.
//!
//! Learned while it runs, nothing is known beforehand: each job run is noted
//! with who put it and which one its worker ran before. Behind each wait of
//! the main thread the chain is followed back from the job that ended it. A
//! kind of job (its function) that was on a chain in `percent` of its runs
//! over the last frames is put one priority up, until that is no longer so.
//! No more than [`SHARE`] of all job time goes up: what is before everything
//! is before nothing.
//!
//! That alone won little, for half of the time in line no worker was busy
//! that could have been faster: one slept. The title wakes a worker for each
//! 16 of the outstanding weight, so a light job put beside a few long ones
//! waits until one of those ends. `LARP_JOB_ORDER_WAKE=1`: a job of a kind
//! waited for wakes one worker if one sleeps. (Also where a worker between two
//! jobs puts it: that one has its next job already, or it would have kept
//! this one instead of putting it.)

use std::cell::Cell;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, AtomicU64, AtomicUsize, Ordering::*};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

/// A ring of a queue, one for each priority.
const RING: usize = 0x6008;
/// The title's four queues: rings at +8, the highest priority at +0x18.
const POOLS: usize = 0x71b_fd00;
/// Where the main thread's turn comes round (`5098940` returns here).
const TURN: usize = 0x6c_539a;
/// `(queue, n)`: as many workers of the queue run as `n` says, or all.
pub(super) const WAKE: usize = 0x4da_4240;

const RUNS: usize = 1 << 17;
const PLACES: usize = 1 << 15;
const KINDS: usize = 1 << 12;
const ENDED: usize = 32;
/// Most of the job time put up, in percent.
const SHARE: u64 = 30;
/// Turns after which what was seen counts half.
const HALF: u32 = 14;
/// Shorter waits of the main thread are left alone (us).
const LEAST_US: u64 = 200;

/// A job put, or run by the worker that opened it.
#[derive(Default)]
struct Run {
    put: AtomicU64,
    began: AtomicU64,
    /// The run it was put by or right behind; the one its worker had before.
    by: AtomicU32,
    before: AtomicU32,
    kind: AtomicU32,
}

#[derive(Default)]
#[repr(align(64))]
struct Kind {
    key: AtomicU64,
    runs: AtomicU32,
    hits: AtomicU32,
    time: AtomicU64,
    /// 0; [`WAITED`]; [`FIRST`].
    up: AtomicU8,
}

/// Waited for by the main thread, but there is no room for it to go first.
const WAITED: u8 = 1;
/// Goes one priority up.
const FIRST: u8 = 2;

#[repr(align(64))]
struct Worker {
    count: AtomicU32,
    ended: [(AtomicU64, AtomicU32); ENDED],
}

/// What a thread knows of itself.
#[derive(Clone, Copy, Default)]
struct Me {
    /// 0 none; its place in the workers + 1.
    worker: u32,
    /// The next number of a run, and where its numbers end.
    next: u32,
    end: u32,
    /// The run it is in or was in last.
    last: u32,
}

struct Book {
    runs: Box<[Run]>,
    /// By job: the number of the run it was put as.
    places: Box<[AtomicU64]>,
    kinds: Box<[Kind]>,
    workers: Box<[Worker]>,
    numbers: AtomicU32,
    known: AtomicU32,
}

fn many<T>(n: usize, make: impl Fn() -> T) -> Box<[T]> {
    std::iter::repeat_with(make).take(n).collect()
}

fn mixed(code: u64, inner: u64) -> u64 {
    ((code ^ inner.rotate_left(29)).wrapping_mul(0x9e37_79b9_7f4a_7c15)).max(1)
}

impl Book {
    fn new() -> Self {
        Self {
            runs: many(RUNS, Run::default),
            places: many(PLACES, || AtomicU64::new(0)),
            kinds: many(KINDS, Kind::default),
            workers: many(64, || Worker { count: AtomicU32::new(0), ended: std::array::from_fn(|_| Default::default()) }),
            numbers: AtomicU32::new(1),
            known: AtomicU32::new(0),
        }
    }

    /// The place of a kind; 0, never put up, where there is no room.
    fn kind(&self, code: u64, inner: u64) -> u32 {
        let key = mixed(code, inner);
        let at = (key >> 40) as usize;
        for i in 0..16 {
            let n = (at + i) % KINDS;
            let kind = &self.kinds[n];
            let held = kind.key.load(Relaxed);
            if n != 0 && (held == key || held == 0 && kind.key.compare_exchange(0, key, Relaxed, Relaxed).map_or_else(|k| k == key, |_| true)) {
                return n as u32;
            }
        }
        0
    }

    fn number(&self, me: &mut Me) -> u32 {
        if me.next == me.end {
            me.next = self.numbers.fetch_add(64, Relaxed);
            me.end = me.next.wrapping_add(64);
        }
        me.next = me.next.wrapping_add(1);
        // (0 is no run.)
        (me.next % RUNS as u32).max(1)
    }

    fn place(&self, job: usize) -> &AtomicU64 {
        &self.places[(job >> 4 ^ job >> 19) % PLACES]
    }

    /// `job` is put: what its kind is said to be ([`Kind::up`]).
    fn put(&self, me: &mut Me, job: usize, kind: u32, now: u64) -> u8 {
        let n = self.number(me);
        let run = &self.runs[n as usize];
        run.put.store(now, Relaxed);
        run.began.store(0, Relaxed);
        run.by.store(me.last, Relaxed);
        run.before.store(0, Relaxed);
        run.kind.store(kind, Relaxed);
        self.place(job).store((job as u64) << 17 | u64::from(n), Release);
        self.kinds[kind as usize].up.load(Relaxed)
    }

    /// `job` begins on this thread: the number of its run.
    fn begin(&self, me: &mut Me, job: usize, kind: u32, now: u64) -> u32 {
        let place = self.place(job);
        let held = place.load(Acquire);
        let n = if held >> 17 == (job as u64) << 17 >> 17 && place.compare_exchange(held, 0, Relaxed, Relaxed).is_ok() {
            (held % RUNS as u64) as u32
        } else {
            // Nobody put it: its worker opened it and took it at once.
            let n = self.number(me);
            self.runs[n as usize].put.store(0, Relaxed);
            n
        };
        let run = &self.runs[n as usize];
        run.kind.store(kind, Relaxed);
        run.before.store(me.last, Relaxed);
        run.began.store(now, Release);
        me.last = n;
        n
    }

    fn end(&self, me: &mut Me, n: u32, kind: u32, began: u64, now: u64) {
        me.last = n;
        if me.worker == 0 {
            me.worker = self.known.fetch_add(1, Relaxed) + 1;
        }
        let kind = &self.kinds[kind as usize];
        kind.runs.fetch_add(1, Relaxed);
        kind.time.fetch_add(now.saturating_sub(began), Relaxed);
        if let Some(worker) = self.workers.get(me.worker as usize - 1) {
            let i = worker.count.load(Relaxed);
            let (at, run) = &worker.ended[i as usize % ENDED];
            run.store(n, Relaxed);
            at.store(now, Relaxed);
            worker.count.store(i.wrapping_add(1), Release);
        }
    }

    /// Follows the chain behind a wait of the main thread from its end back
    /// to its beginning: how many jobs on it had been put.
    fn follow(&self, from: u64, to: u64, us: u64) -> u32 {
        // Who ended it: whose end lies nearest.
        let ended = self.workers.iter().flat_map(|w| w.ended.iter());
        let near = ended.map(|(at, run)| (at.load(Relaxed).abs_diff(to), run.load(Relaxed))).min().filter(|&(d, n)| d < 120 * us && n != 0);
        let Some((_, mut n)) = near else { return 0 };
        let mut hits = 0;
        let mut at = to + 40 * us;
        for _ in 0..200 {
            let run = &self.runs[n as usize];
            let (put, began) = (run.put.load(Relaxed), run.began.load(Acquire));
            // (Later than who followed it: the number has gone round.)
            if n == 0 || began == 0 || began > at {
                break;
            }
            n = if put == 0 {
                at = began;
                run.before.load(Relaxed)
            } else {
                hits += 1;
                self.kinds[run.kind.load(Relaxed) as usize].hits.fetch_add(1, Relaxed);
                at = put;
                run.by.load(Relaxed)
            };
            if at <= from {
                break;
            }
        }
        hits
    }

    /// Says anew which kinds go up: those most often on a chain first, as
    /// long as there is room. How many, and their share of the time.
    fn choose(&self, percent: u32, halve: bool) -> (usize, u64) {
        let mut all = 0;
        let mut wanted = Vec::new();
        for (n, kind) in self.kinds.iter().enumerate().skip(1).filter(|(_, k)| k.key.load(Relaxed) != 0) {
            let (runs, hits, time) = (kind.runs.load(Relaxed), kind.hits.load(Relaxed), kind.time.load(Relaxed));
            all += time;
            if hits >= 2 && u64::from(hits) * 100 >= u64::from(runs) * u64::from(percent) {
                wanted.push((u64::from(hits) * 10_000 / u64::from(runs.max(1)), time, n));
            } else {
                kind.up.store(0, Relaxed);
            }
            if halve {
                // (What is added meanwhile may be lost: a count, not a sum.)
                kind.runs.store(runs / 2, Relaxed);
                kind.hits.store(hits / 2, Relaxed);
                kind.time.store(time / 2, Relaxed);
            }
        }
        wanted.sort_unstable_by(|a, b| b.cmp(a));
        let (mut up, mut taken) = (0, 0);
        for (_, time, n) in wanted {
            let fits = (taken + time) * 100 <= all * SHARE;
            if fits {
                taken += time;
                up += 1;
            }
            self.kinds[n].up.store(if fits { FIRST } else { WAITED }, Relaxed);
        }
        (up, taken * 100 / all.max(1))
    }
}

static PERCENT: AtomicU32 = AtomicU32::new(0);
static BASE: AtomicUsize = AtomicUsize::new(0);
static BOOK: OnceLock<Book> = OnceLock::new();
static SINCE: OnceLock<(Instant, u64)> = OnceLock::new();
/// The waits of the main thread not followed yet, and the turns so far.
static WAITS: Mutex<(Vec<(u64, u64)>, u32)> = Mutex::new((Vec::new(), 0));
static WAITING: AtomicBool = AtomicBool::new(false);
static TURNS: AtomicU32 = AtomicU32::new(0);
static TICKS_US: AtomicU64 = AtomicU64::new(0);
/// Jobs put first, and workers woken for a job.
static PUTS: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];
static WAKES: AtomicBool = AtomicBool::new(false);

thread_local! {
    static ME: Cell<Me> = const { Cell::new(Me { worker: 0, next: 0, end: 0, last: 0 }) };
    static MAIN: Cell<bool> = const { Cell::new(false) };
}

fn asked(value: Option<&str>) -> u32 {
    value.and_then(|v| v.trim().parse().ok()).filter(|p| (1..=100).contains(p)).unwrap_or(0)
}

pub(super) fn wanted() -> bool {
    asked(std::env::var("LARP_JOB_ORDER").ok().as_deref()) != 0
}

#[inline]
pub(super) fn on() -> bool {
    PERCENT.load(Relaxed) != 0
}

/// The hooks are in place (`super::job_log`, which has them).
pub(super) fn begin(base: usize, now: u64) {
    let percent = asked(std::env::var("LARP_JOB_ORDER").ok().as_deref());
    if percent == 0 {
        return;
    }
    BASE.store(base, Relaxed);
    let _ = SINCE.set((Instant::now(), now));
    let _ = BOOK.set(Book::new());
    WAKES.store(std::env::var("LARP_JOB_ORDER_WAKE").is_ok_and(|v| v.trim() == "1"), Relaxed);
    PERCENT.store(percent, Release);
    tracing::info!(percent, wakes = WAKES.load(Relaxed), "title: jobs its main thread waits for go first, learned as it runs (LARP_JOB_ORDER)");
}

/// Where to put `job`, its queue's rings or one ring up, and the queue to
/// give to [`wake`] behind that (0: none).
///
/// # Safety
/// As the title's put is called: `rings` a queue's rings, `job` its job.
pub(super) unsafe fn put(rings: usize, job: usize, code: u64, inner: u64, now: u64) -> (usize, usize) {
    let Some(book) = BOOK.get() else { return (rings, 0) };
    let mut me = ME.get();
    let up = book.put(&mut me, job, book.kind(code, inner), now);
    ME.set(me);
    if up == 0 {
        return (rings, 0);
    }
    // SAFETY: the title's own queues, live since before its first job.
    let (queue, top, priority) = unsafe {
        let (pool, priority) = (((job + 0xb) as *const u8).read(), ((job + 0xc) as *const u8).read());
        if pool >= 4 {
            return (rings, 0);
        }
        let queue = BASE.load(Relaxed) + POOLS + 64 * usize::from(pool);
        if ((queue + 8) as *const usize).read() != rings {
            return (rings, 0);
        }
        (queue, ((queue + 0x18) as *const i32).read(), i32::from(priority))
    };
    let to = if up == FIRST && priority < top {
        PUTS[0].fetch_add(1, Relaxed);
        rings + RING
    } else {
        rings
    };
    (to, if WAKES.load(Relaxed) { queue } else { 0 })
}

/// How many workers of `queue` are up, if one sleeps.
///
/// # Safety
/// `queue` is a queue of the title.
pub(super) unsafe fn one_sleeps(queue: usize) -> Option<u32> {
    // SAFETY: its workers, 0x40 apart, and their number; each says at 0x10
    // whether it is up, which others change under us: a glance.
    unsafe {
        let (workers, many) = ((queue as *const usize).read(), ((queue + 0x14) as *const u32).read());
        if workers == 0 || many > 64 {
            return None;
        }
        let up = (0..many as usize).filter(|i| AtomicU32::from_ptr((workers + i * 0x40 + 0x10) as *mut u32).load(Relaxed) != 0).count() as u32;
        (up < many).then_some(up)
    }
}

/// A job waited for lies in `queue`: wakes one worker that may take it, the
/// queue's own or one of those that take from it when they have none.
///
/// # Safety
/// `queue` is a queue of the title; the job was put.
pub(super) unsafe fn wake(queue: usize) {
    // SAFETY: the title's own wake, called as it does; the queue at 0x28 is
    // the one its own put wakes next.
    unsafe {
        let next = ((queue + 0x28) as *const usize).read();
        for queue in [queue, next] {
            if queue != 0
                && let Some(up) = one_sleeps(queue)
            {
                PUTS[1].fetch_add(1, Relaxed);
                let wake: unsafe extern "win64" fn(usize, u32) = std::mem::transmute(BASE.load(Relaxed) + WAKE);
                wake(queue, up + 1);
                return;
            }
        }
    }
}

/// Around a job's run.
pub(super) fn run<R>(job: usize, code: u64, inner: u64, now: impl Fn() -> u64, run: impl FnOnce() -> R) -> R {
    let Some(book) = BOOK.get() else { return run() };
    let mut me = ME.get();
    let (kind, began) = (book.kind(code, inner), now());
    let n = book.begin(&mut me, job, kind, began);
    ME.set(me);
    let done = run();
    // (The job may have put others or run some itself.)
    let mut me = ME.get();
    let ended = now();
    book.end(&mut me, n, kind, began, ended);
    ME.set(me);
    if WAITING.load(Relaxed) {
        learn(book, ended);
    }
    done
}

/// The main thread waited, `[from, to)`, and returns to `back`.
pub(super) fn waited(from: u64, to: u64, back: usize) {
    if back.wrapping_sub(BASE.load(Relaxed)) == TURN {
        MAIN.set(true);
        TURNS.fetch_add(1, Relaxed);
    }
    let us = TICKS_US.load(Relaxed);
    if !MAIN.get() || to - from < LEAST_US * us.max(1) {
        return;
    }
    // (Who holds it has it for some microseconds: this wait is let go.)
    if let Ok(mut waits) = WAITS.try_lock()
        && waits.0.len() < 64
    {
        waits.0.push((from, to));
        WAITING.store(true, Relaxed);
    }
}

/// A worker between two jobs follows the waits that ended a while ago.
#[cold]
fn learn(book: &Book, now: u64) {
    let Ok(mut waits) = WAITS.try_lock() else { return };
    let us = TICKS_US.load(Relaxed).max(1);
    waits.0.retain(|&(from, to)| {
        // (The job that ended it may itself end a little later.)
        let ready = now > to + 60 * us;
        if ready {
            book.follow(from, to, us);
        }
        !ready
    });
    WAITING.store(!waits.0.is_empty(), Relaxed);
    let turns = TURNS.load(Relaxed);
    if turns.wrapping_sub(waits.1) < 2 {
        return;
    }
    let halve = turns / HALF != waits.1 / HALF;
    let report = turns / 1024 != waits.1 / 1024;
    waits.1 = turns;
    if let Some((then, ticks)) = SINCE.get() {
        TICKS_US.store((now.saturating_sub(*ticks) as f64 / then.elapsed().as_secs_f64() / 1e6) as u64, Relaxed);
    }
    let (up, share) = book.choose(PERCENT.load(Relaxed), halve);
    if report {
        tracing::info!(turns, kinds = up, share, moved = PUTS[0].swap(0, Relaxed) / 1024, woken = PUTS[1].swap(0, Relaxed) / 1024, "title: kinds of jobs put first, their share of the job time (%), jobs a turn, workers woken for one (LARP_JOB_ORDER)");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chain_is_followed_through_puts_and_through_the_worker() {
        let book = Book::new();
        let (mut a, mut b, mut main) = (Me::default(), Me::default(), Me::default());
        let k: Vec<u32> = (0..5).map(|i| book.kind(0x1000 + i, 0)).collect();
        // The main thread puts 1; a runs it, puts 2 behind it and goes on
        // with 3 at once, which puts 4. b runs 4 (on the chain) and 2 (not).
        assert_eq!(book.put(&mut main, 0x10, k[0], 1000), 0);
        let n = book.begin(&mut a, 0x10, k[0], 1100);
        book.end(&mut a, n, k[0], 1100, 1200);
        book.put(&mut a, 0x20, k[1], 1210);
        let n = book.begin(&mut a, 0x30, k[2], 1220);
        book.put(&mut a, 0x40, k[3], 1300);
        book.end(&mut a, n, k[2], 1220, 1310);
        let n = book.begin(&mut b, 0x40, k[3], 1500);
        book.end(&mut b, n, k[3], 1500, 1900);
        let n = book.begin(&mut b, 0x20, k[1], 1901);
        book.end(&mut b, n, k[1], 1901, 2300);
        assert_eq!(book.follow(1000, 1900, 1), 1 + 1);
        let hits: Vec<u32> = k.iter().map(|&k| book.kinds[k as usize].hits.load(Relaxed)).collect();
        assert_eq!(hits, [1, 0, 0, 1, 0]);
        // Nothing before the wait began.
        book.follow(1400, 1900, 1);
        assert_eq!(book.kinds[k[0] as usize].hits.load(Relaxed), 1);
        assert_eq!(book.kinds[k[3] as usize].hits.load(Relaxed), 2);
    }

    #[test]
    fn a_job_put_again_is_another_run_and_one_taken_at_once_was_not_put() {
        let (book, mut me) = (Book::new(), Me::default());
        let k = book.kind(1, 2);
        book.put(&mut me, 0x7fff_0000_1230, k, 10);
        let first = book.begin(&mut me, 0x7fff_0000_1230, k, 20);
        let second = book.begin(&mut me, 0x7fff_0000_1230, k, 30);
        assert_ne!(first, second);
        assert_eq!(book.runs[first as usize].put.load(Relaxed), 10);
        assert_eq!(book.runs[second as usize].put.load(Relaxed), 0);
        assert_eq!(book.runs[second as usize].before.load(Relaxed), first);
    }

    #[test]
    fn kinds_go_up_by_how_often_they_are_waited_for_and_come_down_again() {
        let book = Book::new();
        let set = |code, runs, hits, time| {
            let k = book.kind(code, 0) as usize;
            book.kinds[k].runs.store(runs, Relaxed);
            book.kinds[k].hits.store(hits, Relaxed);
            book.kinds[k].time.store(time, Relaxed);
            k
        };
        let (often, big, seldom, once) = (set(1, 100, 50, 10), set(2, 100, 40, 40), set(3, 100, 1, 40), set(4, 10, 1, 10));
        let up = |k: usize| book.kinds[k].up.load(Relaxed);
        // `big` is 40% of the time and stays where it is.
        assert_eq!(book.choose(2, false), (1, 10));
        assert_eq!([often, big, seldom, once].map(up), [FIRST, WAITED, 0, 0]);
        for _ in 0..6 {
            book.choose(2, true);
        }
        assert_eq!(up(often), 0, "not waited for any longer");
    }

    #[test]
    fn a_sleeper_is_seen_among_a_queues_workers() {
        let mut workers = [[0u32; 16]; 3];
        let mut queue = [0u64; 8];
        queue[0] = workers.as_mut_ptr() as u64;
        queue[2] = 3 << 32;
        let at = queue.as_ptr() as usize;
        workers[0][4] = 1;
        workers[2][4] = 1;
        // SAFETY: a queue as the title's, here.
        assert_eq!(unsafe { one_sleeps(at) }, Some(2));
        workers[1][4] = 1;
        assert_eq!(unsafe { one_sleeps(at) }, None);
        queue[0] = 0;
        assert_eq!(unsafe { one_sleeps(at) }, None);
    }

    #[test]
    fn off_unless_asked_for() {
        assert_eq!([None, Some(""), Some("0"), Some("on"), Some("2"), Some("101")].map(asked), [0, 0, 0, 0, 2, 0]);
    }
}
