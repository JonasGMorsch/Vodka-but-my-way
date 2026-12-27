//! `LARP_JOB_SPREAD=<us>` (0, off, by default): no job worker sleeps while a
//! job it may take lies in line.
//!
//! The title's job workers come in groups with a queue each; a worker with
//! nothing in its own queue takes from the queue behind it. But it must be
//! awake for that, and who adds jobs wakes one worker for each 16 of the
//! outstanding jobs' weight, and one of the other group only for what is
//! beyond all of the first. So with the first group in a few long jobs, light
//! ones lay in line behind them while the other group slept: 28 ms of
//! workers' time a turn on a fast drive, and half of the time the main
//! thread's chain of jobs stood in line.
//!
//! Here, whoever adds jobs, and each worker that takes one, looks whether more
//! are left in line. If so it wakes one worker, of the queue's own group or
//! else of the group behind, at most one a queue in the time given. The woken
//! one does the same: a line that lasts gets all the workers, one that is
//! gone at once gets one.
//!
//! A worker that has run a job keeps one of those that waited for it, puts the
//! others in line, and tells of them only if they weigh more than the job did.
//! It then runs the one kept without a look at the queue. Most of the lines
//! nobody came for were left like that: so it looks behind each such put too.
//!
//! The title also loses track of who sleeps. A worker says it is idle, looks
//! once more, and goes on with the job if it finds one, still said to be idle;
//! and one woken twice comes back from its sleep like that. Wakes then go to
//! it, for nothing, and are left over for its next sleep, which ends at once
//! the same way. So here a worker that takes a job says that it is up.

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering::*};

/// The queues, 64 bytes apart, and how many.
const POOLS: usize = 0x71b_fd00;
const MANY: usize = 4;
/// `(queue, weight)`: wakes for the outstanding weight, after jobs were put.
const SIGNAL: usize = 0x4da_4200;
/// push rsi; push rdi; sub rsp, 0x28
const SIGNAL_CODE: [u8; 6] = [0x56, 0x57, 0x48, 0x83, 0xec, 0x28];
const POP: usize = 0x4d9_d9f0;
/// The worker's two looks for a job, `call POP`: at its own queue, and at the
/// one behind it.
const LOOKS: [(usize, [u8; 5]); 2] = [(0x221_c25c, [0xe8, 0x8f, 0x17, 0xb8, 0x02]), (0x221_c38a, [0xe8, 0x61, 0x16, 0xb8, 0x02])];
const PUT: usize = 0x4da_41a0;
/// The worker puts a job in line behind one it ran, `call PUT`; the queue is
/// in `r14`.
const LEFT: (usize, [u8; 5]) = (0x221_c315, [0xe8, 0x86, 0x7e, 0xb8, 0x02]);
/// Time stamps in a microsecond, about; the time given is a rule of thumb.
const TICKS: u64 = 2300;

/// When a worker was last woken for the queue, and how many were.
#[repr(align(64))]
struct Last {
    at: AtomicU64,
    own: AtomicU64,
    other: AtomicU64,
}
static LAST: [Last; MANY] = [const { Last { at: AtomicU64::new(0), own: AtomicU64::new(0), other: AtomicU64::new(0) } }; MANY];
static BASE: AtomicUsize = AtomicUsize::new(0);
static SIGNAL_AS_WAS: AtomicUsize = AtomicUsize::new(0);
static APART: AtomicU64 = AtomicU64::new(0);

/// Whether it is this caller's turn to wake one for the queue.
fn turn(last: &AtomicU64, now: u64, apart: u64) -> bool {
    let was = last.load(Relaxed);
    now.wrapping_sub(was) >= apart && last.compare_exchange(was, now, Relaxed, Relaxed).is_ok()
}

/// Wakes one worker if `queue` has a line and one that may take from it
/// sleeps.
///
/// # Safety
/// `queue` is a live queue of the title.
unsafe fn spread(queue: usize) {
    let base = BASE.load(Relaxed);
    let Some(last) = LAST.get(queue.wrapping_sub(base + POOLS) / 64) else { return };
    // SAFETY: always there on x86-64.
    let now = unsafe { core::arch::x86_64::_rdtsc() };
    let apart = APART.load(Relaxed);
    if now.wrapping_sub(last.at.load(Relaxed)) < apart {
        return;
    }
    // SAFETY: the title's own fields, and its own wake called as it does. The
    // queue at 0x28 is the one its own signal wakes next.
    unsafe {
        if !super::job_wait::holds(queue as *mut u8) {
            return;
        }
        let next = ((queue + 0x28) as *const usize).read();
        for (which, count) in [(queue, &last.own), (next, &last.other)] {
            if which != 0
                && let Some(up) = super::job_order::one_sleeps(which)
            {
                if turn(&last.at, now, apart) {
                    count.fetch_add(1, Relaxed);
                    let workers = (which as *const usize).read();
                    let one = (0..16).find(|i| *i < ((which + 0x14) as *const u32).read() as usize && AtomicU32::from_ptr((workers + i * 0x40 + 0x10) as *mut u32).load(Relaxed) == 0);
                    if let Some(me) = one.and_then(|i| SEEN.get(index(which)).map(|s| &s[i])) {
                        me.woken.store(now, Relaxed);
                    }
                    let wake: unsafe extern "win64" fn(usize, u32) = std::mem::transmute(base + super::job_order::WAKE);
                    wake(which, up + 1);
                }
                return;
            }
        }
        // Nobody sleeps, they say.
        if let Some(them) = SEEN.get(index(next))
            && next != 0
            && them.iter().any(|w| (1..now.saturating_sub(1000 * TICKS)).contains(&w.looked.load(Relaxed)))
            && turn(&last.at, now, apart)
        {
            LATE[index(next)][4].fetch_add(1, Relaxed);
        }
    }
}

unsafe extern "win64" fn signal(queue: usize, weight: u32) {
    // SAFETY: as the title calls it.
    unsafe {
        let was: unsafe extern "win64" fn(usize, u32) = std::mem::transmute(SIGNAL_AS_WAS.load(Relaxed));
        was(queue, weight);
        spread(queue);
    }
}

/// What is known of a worker: when it was woken last by [`spread`] and has not
/// been seen since (0: it has), and when it looked for a job last.
struct Seen {
    woken: AtomicU64,
    looked: AtomicU64,
}
static SEEN: [[Seen; 16]; MANY] = [const { [const { Seen { woken: AtomicU64::new(0), looked: AtomicU64::new(0) } }; 16] }; MANY];
/// By queue: how long from the wake to the worker's look: under 20, 100, 500
/// us and longer; and looks for a sleeper that found none in the other group,
/// though one had not looked for a job for a millisecond.
static LATE: [[AtomicU64; 5]; MANY] = [const { [const { AtomicU64::new(0) }; 5] }; MANY];

fn index(queue: usize) -> usize {
    queue.wrapping_sub(BASE.load(Relaxed) + POOLS) / 64
}

/// `worker` looks for a job.
///
/// # Safety
/// As [`is_up`].
unsafe fn seen(worker: usize) {
    // SAFETY: the title's own fields: its queue and its number there.
    let (queue, n) = unsafe { (((worker + 8) as *const usize).read(), ((worker + 0x20) as *const u32).read() as usize) };
    let q = index(queue);
    let Some(me) = SEEN.get(q).and_then(|s| s.get(n)) else { return };
    // SAFETY: always there on x86-64.
    let now = unsafe { core::arch::x86_64::_rdtsc() };
    if me.looked.swap(now, Relaxed) == 0 {
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetCurrentThread() -> isize;
            fn GetCurrentThreadId() -> u32;
            fn GetThreadPriority(thread: isize) -> i32;
            // (A mask of cores, their group, and three words kept.)
            fn GetThreadGroupAffinity(thread: isize, at: *mut [u64; 2]) -> i32;
        }
        // SAFETY: plain questions about this thread.
        let (thread, priority, cores) = unsafe {
            let (mut at, me) = ([0; 2], GetCurrentThread());
            GetThreadGroupAffinity(me, &mut at);
            (GetCurrentThreadId(), GetThreadPriority(me), at[0])
        };
        tracing::info!(queue = q, worker = n, thread, priority, cores = format_args!("{cores:#x}"), "title: a job worker");
    }
    let woken = me.woken.swap(0, Relaxed);
    if woken != 0 {
        let us = now.saturating_sub(woken) / TICKS;
        LATE[q][[20, 100, 500].iter().filter(|&&m| us >= m).count()].fetch_add(1, Relaxed);
    }
}

/// Workers that took a job while said to be idle.
static MISTAKEN: AtomicU64 = AtomicU64::new(0);

/// `worker` takes a job: it is up.
///
/// # Safety
/// `worker` is a job worker of the title, the caller's.
unsafe fn is_up(worker: usize) {
    // SAFETY: the title's own word for it, written by its wakes as well.
    let up = unsafe { AtomicU32::from_ptr((worker + 0x10) as *mut u32) };
    if up.load(Relaxed) == 0 {
        up.store(1, Relaxed);
        MISTAKEN.fetch_add(1, Relaxed);
    }
}

core::arch::global_asm!(
    r"
    .text
    .globl larp_job_spread_look
larp_job_spread_look:
    mov rdx, rsi
    jmp {pop}
    ",
    pop = sym pop,
);

core::arch::global_asm!(
    r"
    .text
    .globl larp_job_spread_left
larp_job_spread_left:
    mov r8, r14
    jmp {left}
    ",
    left = sym left,
);

unsafe extern "C" {
    /// The worker is in `rsi` at both of its looks.
    static larp_job_spread_look: u8;
    /// The job's queue is in `r14` where the worker puts what it does not keep.
    static larp_job_spread_left: u8;
}

unsafe extern "win64" fn left(rings: usize, job: usize, queue: usize) {
    // SAFETY: as the title's worker calls it.
    unsafe {
        let put: unsafe extern "win64" fn(usize, usize) -> usize = std::mem::transmute(BASE.load(Relaxed) + PUT);
        put(rings, job);
        spread(queue);
    }
}

unsafe extern "win64" fn pop(queue: usize, worker: usize) -> usize {
    // SAFETY: as the title's worker calls it.
    unsafe {
        let was: unsafe extern "win64" fn(usize) -> usize = std::mem::transmute(BASE.load(Relaxed) + POP);
        seen(worker);
        let job = was(queue);
        if job != 0 {
            is_up(worker);
            spread(queue);
        }
        job
    }
}

fn wish() -> u64 {
    std::env::var("LARP_JOB_SPREAD").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(0).min(1000)
}

pub(super) fn wanted() -> bool {
    wish() != 0
}

pub(super) fn install(base: usize) {
    let us = wish();
    if us == 0 {
        return;
    }
    BASE.store(base, Relaxed);
    APART.store(us * TICKS, Relaxed);
    // SAFETY: whole instructions of the verified image, which does not run
    // yet; the hooks have the replaced functions' signatures.
    let placed = unsafe {
        larp_loader::detour(base + SIGNAL, &SIGNAL_CODE, &[], signal as *const () as usize, &SIGNAL_AS_WAS)
            .map_err(|e| e.to_string())
            .and_then(|()| LOOKS.iter().try_for_each(|(at, code)| larp_loader::call_site(base + at, code, &raw const larp_job_spread_look as usize).map_err(|e| e.to_string())))
            .and_then(|()| larp_loader::call_site(base + LEFT.0, &LEFT.1, &raw const larp_job_spread_left as usize).map_err(|e| e.to_string()))
    };
    match placed {
        Ok(()) => tracing::info!(us, "title: no job worker sleeps while a job it may take is in line (LARP_JOB_SPREAD)"),
        Err(e) => tracing::warn!("title: job spread not placed whole: {e}"),
    }
    std::thread::spawn(move || {
        static SAID: AtomicBool = AtomicBool::new(false);
        loop {
            std::thread::sleep(std::time::Duration::from_secs(20));
            let n = |f: fn(&Last) -> &AtomicU64| LAST.each_ref().map(|l| f(l).swap(0, Relaxed) / 20);
            let (own, other) = (n(|l| &l.own), n(|l| &l.other));
            let late = LATE.each_ref().map(|l| l.each_ref().map(|n| n.swap(0, Relaxed) / 20));
            tracing::info!(?late, "title: from a wake to the worker, by queue: under 20 us, 100, 500, longer; nobody asleep but one not seen for 1 ms");
            let mistaken = MISTAKEN.swap(0, Relaxed) / 20;
            tracing::info!(?own, ?other, mistaken, "title: workers woken a second for a line, by queue: of its group, of the one behind; jobs taken by workers said to be idle (LARP_JOB_SPREAD)");
            if own != [0; MANY] && !SAID.swap(true, Relaxed) {
                // SAFETY: the queues are live once workers were woken.
                let pools = std::array::from_fn::<_, MANY, _>(|i| unsafe {
                    let q = base + POOLS + 64 * i;
                    let at = |o: usize| ((q + o) as *const usize).read();
                    let which = |p: usize| if p == 0 { -1 } else { (p.wrapping_sub(base + POOLS) / 64) as i64 };
                    (((q + 0x14) as *const u32).read(), which(at(0x28)), which(at(0x30)))
                });
                tracing::info!(?pools, "title: its job queues: workers, queue woken next, queue taken from next");
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_calls_name_the_pop_and_the_put() {
        for ((at, code), what) in [(LOOKS[0], POP), (LOOKS[1], POP), (LEFT, PUT)] {
            let to = i32::from_le_bytes(code[1..].try_into().unwrap());
            assert_eq!((at + 5).wrapping_add_signed(to as isize), what);
        }
    }

    #[test]
    fn one_is_woken_in_the_time_given() {
        let last = AtomicU64::new(1000);
        assert!(!turn(&last, 1099, 100));
        assert!(turn(&last, 1100, 100));
        assert!(!turn(&last, 1100, 100));
        assert!(turn(&last, 1200, 100));
        let won = AtomicU64::new(0);
        std::thread::scope(|s| {
            for _ in 0..8 {
                s.spawn(|| won.fetch_add(u64::from(turn(&last, 9000, 100)), Relaxed));
            }
        });
        assert_eq!(won.load(Relaxed), 1);
    }

    #[test]
    fn who_takes_a_job_is_up() {
        let mut worker = [0u32; 16];
        // SAFETY: a worker as the title's, here.
        unsafe { is_up(worker.as_mut_ptr() as usize) };
        // SAFETY: as above.
        assert_eq!(unsafe { worker.as_ptr().add(4).read_volatile() }, 1);
    }

    /// Queues that lie elsewhere than the title's are left alone.
    #[test]
    fn a_queue_not_known_is_left_alone() {
        let queue = [0usize; 8];
        // SAFETY: nothing of the queue is read.
        unsafe { spread(queue.as_ptr() as usize) };
        assert!(LAST.iter().all(|l| l.at.load(Relaxed) == 0));
    }
}
