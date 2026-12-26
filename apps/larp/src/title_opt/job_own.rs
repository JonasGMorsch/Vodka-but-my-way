//! `LARP_JOBS_OWN=1` (off by default): the title's job workers run our loop.
//!
//! The title has eight workers with one queue and five with another. The five
//! take from the eight's queue when they have nothing, but only while awake,
//! and the eight never from the five's. A worker is woken for each 16 of
//! outstanding weight; what a worker puts in line between two jobs is told of
//! only if it weighs more than the job before. On a fast drive the five were
//! all out for 11 of 29 ms a turn, half a millisecond and more at a time,
//! while the eight took 2,400 jobs, some after 0.4 ms in line.
//!
//! Here the jobs, their dependants, the title's rings and its order (a
//! worker's own queue first, higher priority first) are as they were, and
//! - every worker of the two groups takes from both queues; of the eight, no
//!   more than [`GUESTS`] at a time from the other, so that long jobs there
//!   leave workers for the first;
//! - who has put jobs in line sees to it that somebody comes: a worker that is
//!   searching, or else one or two that sleep are woken. Who finds a job while
//!   searching does the same before running it, so a long line gets all of
//!   them, each waking the next;
//! - a worker with nothing to do searches for `LARP_JOBS_SPIN_US` (0) before
//!   it sleeps, `LARP_JOBS_SEARCHERS` (1) at a time at most. More of either
//!   shortened the line (4.9 to 3.4 ms a turn) and made the jobs slower by as
//!   much (12.7 to 14.0 on the main thread's chain): the frame stayed, at 60
//!   ms more CPU;
//! - `LARP_JOBS_WORKERS` (8, the title's; to 16) is the first group's size.
//!
//! No job is left lying: who puts one looks for a searcher or a sleeper after
//! that, and who goes to sleep says so and then looks at the line once more.

use std::mem::MaybeUninit;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU16, AtomicU32, AtomicU64, AtomicUsize, Ordering::*, fence};

/// The queues, 64 bytes apart, and how many.
const POOLS: usize = 0x71b_fd00;
const MANY: usize = 4;
/// A ring of a queue, one for each priority: write and read cursors, 2048
/// turns at 8, 2048 jobs at 0x2008.
const RING: usize = 0x6008;
const SLOTS: u32 = 2048;
/// How many of the first group may be in jobs of the second's queue at once.
const GUESTS: u32 = 4;
/// Workers that search at once, asleep a moment ago or about to sleep.
const SEARCHERS: i32 = 1;
/// What the first group is made from: highest priority, workers, their thread
/// priority.
const FIRST_MADE: usize = 0x618_8d28;
const FIRST_CODE: [u8; 12] = [6, 0, 0, 0, 8, 0, 0, 0, 2, 0, 0, 0];
/// Time stamps in a microsecond, about.
const TICKS: u64 = 2300;

/// `(queue, weight)`: wakes for the outstanding weight, after jobs were put.
const SIGNAL: usize = 0x4da_4200;
/// push rsi; push rdi; sub rsp, 0x28
const SIGNAL_CODE: [u8; 6] = [0x56, 0x57, 0x48, 0x83, 0xec, 0x28];
/// `(rings, job)`
const PUT: usize = 0x4da_41a0;
/// The waits and releases of a semaphore, as the title's worker calls them.
const SLEEP: usize = 0x17_84d0;
const RELEASE: usize = 0x5930;
/// The worker's loop begins: xor ebx, ebx; lea r15, [the queues]. The worker
/// is in `rsi`.
const LOOP: usize = 0x221_c246;
const LOOP_CODE: [u8; 9] = [0x31, 0xdb, 0x4c, 0x8d, 0x3d, 0xb1, 0x3a, 0xfa, 0x04];
/// mov [rsp + 0x28], rsi; in its place a jump to the function's end.
const THEN: usize = 0x221_c24f;
const THEN_CODE: [u8; 5] = [0x48, 0x89, 0x74, 0x24, 0x28];
const END: usize = 0x221_c3d2;

/// The workers that may take from the same queues.
#[repr(align(128))]
struct Group {
    /// A bit for each worker asleep, or about to be: 16 for each queue.
    idle: AtomicU32,
    /// Workers that look for a job or were woken to.
    searching: AtomicI32,
    /// Workers of the first queue in jobs of the second.
    guests: AtomicU32,
    /// The semaphore each sleeps on.
    beds: [AtomicUsize; 32],
}

/// Wakes, sleeps, jobs found while searching, jobs taken from the other queue.
#[repr(align(128))]
struct Counts([AtomicU64; 4]);

struct Jobs {
    pools: usize,
    /// The title's put, if somebody listens there.
    put: Option<unsafe extern "win64" fn(usize, usize) -> usize>,
    run: unsafe fn(usize) -> bool,
    sleep: unsafe extern "win64" fn(usize),
    release: unsafe extern "win64" fn(usize),
    spin: u64,
    searchers: i32,
    groups: [Group; MANY],
    counts: Counts,
}

fn now() -> u64 {
    // SAFETY: always there on x86-64.
    unsafe { core::arch::x86_64::_rdtsc() }
}

/// The word at `at`.
///
/// # Safety
/// `at` is an aligned word that lives on.
unsafe fn word<'a>(at: usize) -> &'a AtomicU32 {
    // SAFETY: the caller's.
    unsafe { AtomicU32::from_ptr(at as *mut u32) }
}

/// Puts `job` in the ring as the title does.
///
/// # Safety
/// `ring` is a live ring.
unsafe fn push(ring: usize, job: usize) {
    // SAFETY: a ring's fields.
    unsafe {
        loop {
            let w = word(ring).load(Relaxed);
            let turn = word(ring + 8 + 4 * (w % SLOTS) as usize);
            if turn.load(Acquire) != w {
                // Another was first, or the ring is full.
                std::hint::spin_loop();
                continue;
            }
            if word(ring).compare_exchange(w, w.wrapping_add(1), SeqCst, Relaxed).is_ok() {
                ((ring + 0x2008 + 8 * (w % SLOTS) as usize) as *mut usize).write_volatile(job);
                turn.store(w.wrapping_add(1), Release);
                return;
            }
        }
    }
}

/// Takes a job from the ring as the title does; 0: none.
///
/// # Safety
/// As [`push`].
unsafe fn pull(ring: usize) -> usize {
    // SAFETY: a ring's fields.
    unsafe {
        loop {
            let r = word(ring + 4).load(Relaxed);
            let turn = word(ring + 8 + 4 * (r % SLOTS) as usize);
            let next = r.wrapping_add(1);
            let has = turn.load(Acquire);
            if has == next {
                if word(ring + 4).compare_exchange(r, next, SeqCst, Relaxed).is_ok() {
                    let job = ((ring + 0x2008 + 8 * (r % SLOTS) as usize) as *const usize).read_volatile();
                    turn.store(r.wrapping_add(SLOTS), Release);
                    return job;
                }
            } else if (has.wrapping_sub(next) as i32) < 0 {
                return 0;
            }
            std::hint::spin_loop();
        }
    }
}

impl Jobs {
    fn queue(&self, pool: usize) -> usize {
        self.pools + 64 * pool
    }

    /// The group of a queue: the first two are one.
    fn group(&self, pool: usize) -> &Group {
        &self.groups[if pool == 1 { 0 } else { pool }]
    }

    /// The queue's rings; 0 until the title has made them, which it does behind
    /// the start of the first queue's workers.
    unsafe fn rings(&self, pool: usize) -> usize {
        // SAFETY: the queue's own word, written once.
        unsafe { AtomicUsize::from_ptr((self.queue(pool) + 8) as *mut usize).load(Acquire) }
    }

    /// Jobs in line in a queue from `least` priority on.
    ///
    /// # Safety
    /// The title's queues are live; here and in all that follows.
    unsafe fn line(&self, pool: usize, least: i32) -> u32 {
        let q = self.queue(pool);
        // SAFETY: the queue's fields: the highest priority, the rings.
        unsafe {
            let rings = self.rings(pool);
            let top = ((q + 0x18) as *const i32).read();
            if rings == 0 {
                return 0;
            }
            (least..=top)
                .map(|p| {
                    let ring = rings + p as usize * RING;
                    // (Read first: never more taken than put.)
                    let r = word(ring + 4).load(SeqCst);
                    (word(ring).load(SeqCst).wrapping_sub(r) as i32).max(0) as u32
                })
                .sum()
        }
    }

    unsafe fn first(&self, pool: usize) -> usize {
        let q = self.queue(pool);
        // SAFETY: as in `line`.
        unsafe {
            let rings = self.rings(pool);
            let top = ((q + 0x18) as *const i32).read();
            if rings == 0 {
                return 0;
            }
            for p in (0..=top).rev() {
                let ring = rings + p as usize * RING;
                if word(ring).load(Relaxed) != word(ring + 4).load(Relaxed) {
                    let job = pull(ring);
                    if job != 0 {
                        return job;
                    }
                }
            }
        }
        0
    }

    /// A job for a worker of `pool`; `guest`: it is one of the first group in
    /// a job of the second queue, until its next look.
    unsafe fn take(&self, pool: usize, guest: &mut bool) -> usize {
        if std::mem::take(guest) {
            self.group(pool).guests.fetch_sub(1, Relaxed);
        }
        // SAFETY: the caller's.
        unsafe {
            let job = self.first(pool);
            if job != 0 || pool > 1 {
                return job;
            }
            if pool == 1 {
                let job = self.first(0);
                self.counts.0[3].fetch_add(u64::from(job != 0), Relaxed);
                return job;
            }
            if self.line(1, 0) == 0 {
                return 0;
            }
            let guests = &self.groups[0].guests;
            if guests.fetch_add(1, Relaxed) < GUESTS {
                let job = self.first(1);
                if job != 0 {
                    self.counts.0[3].fetch_add(1, Relaxed);
                    *guest = true;
                    return job;
                }
            }
            guests.fetch_sub(1, Relaxed);
            0
        }
    }

    /// Whether a worker of `pool` would find a job.
    unsafe fn any(&self, pool: usize) -> bool {
        // SAFETY: the caller's.
        unsafe {
            self.line(pool, 0) != 0
                || pool == 1 && self.line(0, 0) != 0
                || pool == 0 && self.line(1, 0) != 0 && self.groups[0].guests.load(Relaxed) < GUESTS
        }
    }

    /// Jobs were put in line, or a searcher has found one: somebody comes for
    /// the rest.
    unsafe fn tell(&self, pool: usize) {
        fence(SeqCst);
        let group = self.group(pool);
        loop {
            let idle = group.idle.load(SeqCst);
            if idle == 0 {
                return;
            }
            // Who may come, by where the jobs are.
            // SAFETY: the caller's.
            let (line, may) = unsafe {
                if pool > 1 {
                    (self.line(pool, 0), idle)
                } else {
                    let (a, b) = (self.line(0, 0), self.line(1, 0));
                    let guests = group.guests.load(Relaxed) < GUESTS;
                    let may = if a != 0 || guests { idle } else { idle & !0xffff };
                    // Best one of the queue's own workers.
                    let own = if a != 0 { may & 0xffff } else { may & !0xffff };
                    (a + b, if own != 0 { own } else { may })
                }
            };
            let searching = group.searching.load(SeqCst);
            if may == 0 || searching >= self.searchers.min(line as i32) {
                return;
            }
            if group.searching.compare_exchange(searching, searching + 1, SeqCst, Relaxed).is_err() {
                continue;
            }
            let who = may & may.wrapping_neg();
            if group.idle.fetch_and(!who, SeqCst) & who == 0 {
                // It got up by itself, or another woke it.
                group.searching.fetch_sub(1, SeqCst);
                continue;
            }
            self.counts.0[0].fetch_add(1, Relaxed);
            // SAFETY: the semaphore of a worker of the title.
            unsafe { (self.release)(group.beds[who.trailing_zeros() as usize].load(Relaxed)) };
        }
    }

    unsafe fn put(&self, pool: usize, job: usize) {
        // SAFETY: the queue's rings, and the job's priority as the title's put
        // reads it.
        unsafe {
            let rings = ((self.queue(pool) + 8) as *const usize).read();
            match self.put {
                Some(put) => {
                    put(rings, job);
                }
                None => push(rings + usize::from(((job + 0xc) as *const u8).read()) * RING, job),
            }
        }
    }

    /// Runs `job` and lets go of what waited for it; one of those, if the
    /// worker is to run it next.
    unsafe fn work(&self, job: usize) -> usize {
        // SAFETY: a job's fields, read as the title's worker does, before it
        // runs: after that it may be another. What waits for it lives until
        // its count is 0.
        unsafe {
            let byte = |at: usize| ((at) as *const u8).read();
            let many = usize::from(byte(job + 0xa));
            let mut kids = [const { MaybeUninit::<usize>::uninit() }; 256];
            for (i, kid) in kids.iter_mut().enumerate().take(many) {
                let at = ((job + 0x10 + 8 * i) as *const usize).read();
                core::arch::x86_64::_mm_prefetch::<{ core::arch::x86_64::_MM_HINT_NTA }>(at as *const i8);
                kid.write(at);
            }
            let (mut weight, pool) = (-i32::from(byte(job + 0xd)), usize::from(byte(job + 0xb)));
            if !(self.run)(job) {
                // Not done: in line again, one priority lower.
                let priority = byte(job + 0xc);
                ((job + 0xc) as *mut u8).write(priority.saturating_sub(1));
                self.put(pool, job);
                return 0;
            }
            let (mut next, mut left, mut other) = (0, false, [false; MANY]);
            for kid in &kids[..many] {
                let kid = kid.assume_init();
                if AtomicU16::from_ptr((kid + 8) as *mut u16).fetch_sub(1, SeqCst) != 1 {
                    continue;
                }
                let (its, heavy) = (usize::from(byte(kid + 0xb)), i32::from(byte(kid + 0xd)));
                if its != pool {
                    word(self.queue(its) + 0x1c).fetch_add(heavy as u32, Relaxed);
                    self.put(its, kid);
                    other[its % MANY] = true;
                    continue;
                }
                weight += heavy;
                if next == 0 && self.line(pool, i32::from(byte(kid + 0xc)) + 1) == 0 {
                    next = kid;
                } else {
                    self.put(pool, kid);
                    left = true;
                }
            }
            word(self.queue(pool) + 0x1c).fetch_add(weight as u32, Relaxed);
            if left {
                self.tell(pool);
            }
            for its in (0..MANY).filter(|&i| other[i]) {
                self.tell(its);
            }
            next
        }
    }

    /// A worker's life.
    unsafe fn live(&self, worker: usize) {
        // SAFETY: the title's worker: its queue, semaphore and number.
        let (queue, bed, n) = unsafe { (((worker + 8) as *const usize).read(), ((worker + 0x18) as *const usize).read(), ((worker + 0x20) as *const u32).read()) };
        let pool = (queue - self.pools) / 64;
        let group = self.group(pool);
        let bit = (n % 16) + if pool == 1 { 16 } else { 0 };
        group.beds[bit as usize].store(bed, Relaxed);
        let (mut guest, mut searching) = (false, false);
        // SAFETY: the caller's, for all of it.
        unsafe {
            loop {
                let mut job = self.take(pool, &mut guest);
                if job == 0 && !searching && group.searching.load(Relaxed) < self.searchers {
                    group.searching.fetch_add(1, SeqCst);
                    searching = true;
                }
                if job == 0 && searching {
                    let from = now();
                    while job == 0 && now() - from < self.spin {
                        for _ in 0..8 {
                            std::hint::spin_loop();
                        }
                        if self.any(pool) {
                            job = self.take(pool, &mut guest);
                        }
                    }
                }
                if job == 0 {
                    // To bed: said first, then a last look.
                    group.idle.fetch_or(1 << bit, SeqCst);
                    if std::mem::take(&mut searching) {
                        group.searching.fetch_sub(1, SeqCst);
                    }
                    fence(SeqCst);
                    if self.any(pool) && group.idle.fetch_and(!(1 << bit), SeqCst) & 1 << bit != 0 {
                        continue;
                    }
                    self.counts.0[1].fetch_add(1, Relaxed);
                    (self.sleep)(bed);
                    // Woken by one of us: a searcher, counted by who woke it.
                    // Else the title ends its workers.
                    searching = group.idle.fetch_and(!(1 << bit), SeqCst) & 1 << bit == 0;
                    if word(queue + 0x20).load(Relaxed) == 0 {
                        if searching {
                            group.searching.fetch_sub(1, SeqCst);
                        }
                        return;
                    }
                    continue;
                }
                if std::mem::take(&mut searching) {
                    self.counts.0[2].fetch_add(1, Relaxed);
                    group.searching.fetch_sub(1, SeqCst);
                    self.tell(pool);
                }
                while job != 0 {
                    job = self.work(job);
                }
            }
        }
    }
}

static JOBS: OnceLock<Jobs> = OnceLock::new();
static SIGNAL_AS_WAS: AtomicUsize = AtomicUsize::new(0);

unsafe extern "win64" fn larp_job_own_live(worker: usize) {
    if let Some(jobs) = JOBS.get() {
        // SAFETY: called in the title's worker, with it.
        unsafe { jobs.live(worker) };
    }
}

unsafe extern "win64" fn signal(queue: usize, _weight: u32) {
    if let Some(jobs) = JOBS.get() {
        let pool = queue.wrapping_sub(jobs.pools) / 64;
        if pool < MANY {
            // SAFETY: the title's queue, as it calls this.
            unsafe { jobs.tell(pool) };
        }
    }
}

core::arch::global_asm!(
    r"
    .text
    .globl larp_job_own_loop
    .globl larp_job_own_loop_end
larp_job_own_loop:
    sub rsp, 0x28
    mov rcx, rsi
    movabs rax, offset {live}
    call rax
    add rsp, 0x28
    ret
larp_job_own_loop_end:
    ",
    live = sym larp_job_own_live,
);

unsafe extern "C" {
    static larp_job_own_loop: u8;
    static larp_job_own_loop_end: u8;
}

unsafe fn plain(job: usize) -> bool {
    // SAFETY: a job's function, called as the title's worker does.
    unsafe {
        let run: unsafe extern "win64" fn(usize) -> u8 = std::mem::transmute((job as *const usize).read());
        run(job) != 0
    }
}

unsafe fn noted(job: usize) -> bool {
    // SAFETY: the caller's.
    unsafe { super::job_log::larp_job_log_run(job) != 0 }
}

pub(super) fn wanted() -> bool {
    std::env::var("LARP_JOBS_OWN").is_ok_and(|v| v.trim() == "1")
}

fn new(pools: usize, spin_us: u64, sleep: unsafe extern "win64" fn(usize), release: unsafe extern "win64" fn(usize)) -> Jobs {
    Jobs {
        pools,
        put: None,
        run: plain,
        sleep,
        release,
        spin: spin_us * TICKS,
        searchers: SEARCHERS,
        groups: [const { Group { idle: AtomicU32::new(0), searching: AtomicI32::new(0), guests: AtomicU32::new(0), beds: [const { AtomicUsize::new(0) }; 32] } }; MANY],
        counts: Counts([const { AtomicU64::new(0) }; 4]),
    }
}

pub(super) fn install(base: usize) {
    if !wanted() {
        return;
    }
    let number = |name: &str, or: u64| std::env::var(name).ok().and_then(|v| v.trim().parse().ok()).unwrap_or(or);
    let spin = number("LARP_JOBS_SPIN_US", 0).min(1000);
    let workers = number("LARP_JOBS_WORKERS", 8).clamp(8, 16) as u8;
    // SAFETY: the title's functions, with these signatures.
    let mut jobs = unsafe { new(base + POOLS, spin, std::mem::transmute::<usize, unsafe extern "win64" fn(usize)>(base + SLEEP), std::mem::transmute::<usize, unsafe extern "win64" fn(usize)>(base + RELEASE)) };
    jobs.searchers = number("LARP_JOBS_SEARCHERS", SEARCHERS as u64).clamp(1, 8) as i32;
    if super::job_log::wanted() {
        jobs.run = noted;
        // SAFETY: as above.
        jobs.put = Some(unsafe { std::mem::transmute::<usize, unsafe extern "win64" fn(usize, usize) -> usize>(base + PUT) });
    }
    if JOBS.set(jobs).is_err() {
        return;
    }
    let (from, to) = (&raw const larp_job_own_loop, &raw const larp_job_own_loop_end);
    let mut jump = [0xe9; 5];
    jump[1..].copy_from_slice(&((END - THEN - 5) as u32).to_le_bytes());
    // SAFETY: whole instructions of the verified image, which does not run
    // yet, and nothing branches into them; behind the stub the function's end
    // gives back the registers it saved. The jump goes in first: a loop with
    // only that ends at once, one with only the stub would run twice.
    let placed = unsafe {
        larp_loader::detour(base + SIGNAL, &SIGNAL_CODE, &[], signal as *const () as usize, &SIGNAL_AS_WAS)
            .and_then(|()| larp_loader::patch(base + THEN, &THEN_CODE, &jump))
            .and_then(|()| larp_loader::call_stub(base + LOOP, &LOOP_CODE, std::slice::from_raw_parts(from, to.addr() - from.addr())))
    };
    if workers != 8 {
        let mut more = FIRST_CODE;
        more[4] = workers;
        // SAFETY: the verified image's own data, read when the group is made.
        if let Err(e) = unsafe { larp_loader::patch(base + FIRST_MADE, &FIRST_CODE, &more) } {
            tracing::warn!("title: job workers stay eight: {e}");
        }
    }
    match placed {
        Ok(()) => tracing::info!(spin, workers, "title: its job workers run our loop, with one line for both groups (LARP_JOBS_OWN)"),
        Err(e) => {
            tracing::error!("title: our job loop is placed in part only, the title cannot run: {e}");
            return;
        }
    }
    std::thread::spawn(|| {
        static ENDED: AtomicBool = AtomicBool::new(false);
        while !ENDED.load(Relaxed) {
            std::thread::sleep(std::time::Duration::from_secs(20));
            if let Some(jobs) = JOBS.get() {
                let [wakes, sleeps, found, across] = jobs.counts.0.each_ref().map(|n| n.swap(0, Relaxed) / 20);
                tracing::info!(wakes, sleeps, found, across, "title: job workers a second: woken, gone to sleep, jobs found searching, jobs taken from the other group's queue (LARP_JOBS_OWN)");
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Condvar, Mutex};
    use std::time::Duration;

    #[derive(Default)]
    struct Bed(Mutex<u32>, Condvar);
    unsafe extern "win64" fn sleep(bed: usize) {
        // SAFETY: a `Bed` of the test.
        let bed = unsafe { &*(bed as *const Bed) };
        let mut n = bed.0.lock().unwrap();
        while *n == 0 {
            let (got, late) = bed.1.wait_timeout(n, Duration::from_secs(20)).unwrap();
            n = got;
            assert!(!late.timed_out() || *n != 0, "a worker sleeps for ever");
        }
        *n -= 1;
    }
    unsafe extern "win64" fn release(bed: usize) {
        // SAFETY: as above.
        let bed = unsafe { &*(bed as *const Bed) };
        *bed.0.lock().unwrap() += 1;
        bed.1.notify_one();
    }

    /// The title's queues in memory of ours, with 3 + 2 workers.
    struct Title {
        pools: Box<[usize; 32]>,
        _rings: Vec<Box<[u32]>>,
        workers: Vec<Box<[usize; 8]>>,
        beds: Vec<Box<Bed>>,
    }
    fn title() -> Title {
        let mut pools = Box::new([0usize; 32]);
        let mut rings = Vec::new();
        for q in 0..4 {
            let mut r = vec![0u32; 7 * RING / 4].into_boxed_slice();
            for p in 0..7 {
                for i in 0..SLOTS as usize {
                    r[p * RING / 4 + 2 + i] = i as u32;
                }
            }
            pools[8 * q + 1] = r.as_mut_ptr() as usize;
            pools[8 * q + 3] = 6;
            pools[8 * q + 4] = 1;
            rings.push(r);
        }
        let at = pools.as_ptr() as usize;
        let (mut workers, mut beds) = (Vec::new(), Vec::new());
        for (q, n) in [(0, 0), (0, 1), (0, 2), (1, 0), (1, 1)] {
            let bed = Box::<Bed>::default();
            let mut w = Box::new([0usize; 8]);
            (w[1], w[3], w[4]) = (at + 64 * q, &raw const *bed as usize, n);
            workers.push(w);
            beds.push(bed);
        }
        Title { pools, _rings: rings, workers, beds }
    }

    static LEFT: AtomicUsize = AtomicUsize::new(0);
    static BAD: AtomicUsize = AtomicUsize::new(0);

    /// As the title's: function, count, kids, queue, priority, weight, kids'
    /// places; behind those: runs so far, runs wanted, and jobs before it.
    #[repr(C)]
    struct Job {
        run: usize,
        waits: AtomicU16,
        many: u8,
        pool: u8,
        priority: AtomicU8,
        weight: u8,
        kids: [usize; 6],
        runs: AtomicU32,
        wanted: u32,
        before: [usize; 6],
    }
    use std::sync::atomic::AtomicU8;

    unsafe extern "win64" fn body(job: usize) -> u8 {
        // SAFETY: a `Job` of the test.
        let job = unsafe { &*(job as *const Job) };
        for &b in job.before.iter().filter(|&&b| b != 0) {
            // SAFETY: as above.
            let b = unsafe { &*(b as *const Job) };
            BAD.fetch_add(usize::from(b.runs.load(SeqCst) != b.wanted), SeqCst);
        }
        for _ in 0..job.weight as usize * 20 {
            std::hint::spin_loop();
        }
        let n = job.runs.fetch_add(1, SeqCst) + 1;
        if n == job.wanted {
            LEFT.fetch_sub(1, SeqCst);
        }
        u8::from(n >= job.wanted)
    }

    #[test]
    fn every_job_runs_once_behind_those_before_it_and_nobody_is_left() {
        let t = title();
        let jobs = Box::leak(Box::new(new(t.pools.as_ptr() as usize, 5, sleep, release)));
        let jobs: &'static Jobs = jobs;
        std::thread::scope(|s| {
            for w in &t.workers {
                let w = w.as_ptr() as usize;
                // SAFETY: the test's own queues and workers outlive the scope.
                s.spawn(move || unsafe { jobs.live(w) });
            }
            let mut seed = 7u64;
            let mut dice = |n: u64| {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                (seed >> 33) % n
            };
            for turn in 0..400 {
                const N: usize = 200;
                let mut graph: Vec<Box<Job>> = (0..N)
                    .map(|_| {
                        Box::new(Job {
                            run: body as *const () as usize,
                            waits: AtomicU16::new(0),
                            many: 0,
                            pool: u8::from(dice(4) == 0),
                            priority: AtomicU8::new(dice(7) as u8),
                            weight: dice(20) as u8,
                            kids: [0; 6],
                            runs: AtomicU32::new(0),
                            wanted: 1 + u32::from(dice(20) == 0),
                            before: [0; 6],
                        })
                    })
                    .collect();
                for i in 1..N {
                    for _ in 0..dice(3) {
                        let k = i.saturating_sub(1 + dice(30) as usize);
                        let (at, from) = (&raw const *graph[i] as usize, &raw const *graph[k] as usize);
                        let many = graph[k].many as usize;
                        if k == i || many == 6 || graph[k].kids.contains(&at) {
                            continue;
                        }
                        graph[k].kids[many] = at;
                        graph[k].many += 1;
                        let n = graph[i].waits.fetch_add(1, SeqCst) as usize;
                        graph[i].before[n] = from;
                    }
                }
                LEFT.store(N, SeqCst);
                let first: Vec<usize> = graph.iter().filter(|j| j.waits.load(SeqCst) == 0).map(|j| &raw const **j as usize).collect();
                for job in first {
                    // SAFETY: a job of the test, in its queue.
                    unsafe {
                        let pool = usize::from(((job + 0xb) as *const u8).read());
                        jobs.put(pool, job);
                        jobs.tell(pool);
                    }
                }
                let from = std::time::Instant::now();
                while LEFT.load(SeqCst) != 0 {
                    std::thread::yield_now();
                    if from.elapsed() > Duration::from_secs(10) {
                        eprintln!("turn {turn}: {} jobs left lying", LEFT.load(SeqCst));
                        std::process::abort();
                    }
                }
                // Their workers are done with them, and asleep again.
                while jobs.groups[0].idle.load(SeqCst).count_ones() != 5 {
                    std::thread::yield_now();
                    if from.elapsed() > Duration::from_secs(10) {
                        eprintln!("turn {turn}: idle {:#x}, searching {}", jobs.groups[0].idle.load(SeqCst), jobs.groups[0].searching.load(SeqCst));
                        std::process::abort();
                    }
                }
                assert!(graph.iter().all(|j| j.runs.load(SeqCst) == j.wanted));
                assert_eq!((jobs.groups[0].searching.load(SeqCst), jobs.groups[0].guests.load(SeqCst)), (0, 0));
            }
            for q in 0..2 {
                // SAFETY: the word that ends the workers.
                unsafe { word(t.pools.as_ptr() as usize + 64 * q + 0x20).store(0, SeqCst) };
            }
            for bed in &t.beds {
                // SAFETY: the test's own.
                unsafe { release(&raw const **bed as usize) };
            }
        });
        assert_eq!(BAD.load(SeqCst), 0, "ran before one it waits for");
        assert!(jobs.counts.0[3].load(Relaxed) > 0);
    }

    #[test]
    fn a_ring_gives_what_was_put_in_order_round_and_round() {
        let t = title();
        let ring = t.pools[1];
        for i in 1..10_000usize {
            // SAFETY: the test's ring.
            unsafe {
                push(ring, i * 2);
                push(ring, i * 2 + 1);
                assert_eq!((pull(ring), pull(ring), pull(ring)), (i * 2, i * 2 + 1, 0));
            }
        }
    }

    #[test]
    fn a_queue_not_made_yet_is_empty() {
        let mut t = title();
        t.pools[9] = 0;
        let jobs = new(t.pools.as_ptr() as usize, 0, sleep, release);
        let mut guest = false;
        // SAFETY: the test's queues.
        unsafe {
            assert_eq!((jobs.line(1, 0), jobs.first(1), jobs.take(0, &mut guest), jobs.any(0)), (0, 0, 0, false));
        }
        assert!(!guest);
    }

    #[test]
    fn the_jump_goes_to_the_functions_end() {
        assert_eq!(THEN, LOOP + LOOP_CODE.len());
        let to = i32::from_le_bytes(LOOP_CODE[5..].try_into().unwrap());
        assert_eq!((LOOP + 9).wrapping_add_signed(to as isize), POOLS);
        assert_eq!(END - THEN - 5, 0x17e);
    }
}
