//! How the title's job workers wait, and how wide its jobs are spread.
//!
//! A worker (`0x221c1f0`) takes jobs from its queue until none is left, calls
//! itself idle, looks once more and sleeps on its semaphore. Who adds a job
//! wakes one worker for every 16 of the outstanding jobs' weight, less those
//! not idle. On a fast drive the eight workers slept 937 times a frame there:
//! each time a system call by who added the job, two thread switches and 6 us
//! until the worker ran.
//!
//! - `LARP_JOB_LOOK_US=<us>` (0, off, by default; 1000 at most): one worker a
//!   queue goes on looking this long before it calls itself idle. The title
//!   counts it among those not idle, so a job it can take wakes nobody.
//!   It looks at its own queue only. A worker with none of its own takes a
//!   job of the queue behind it (`+0x30`) as well; looking there too kept
//!   workers in long jobs of that queue while their own, held for running,
//!   were woken for nothing: a frame of 140 to 170 ms in each of three drives.
//! - `LARP_JOB_SHARE=<weight>` (16, the title's, by default; 1, 2, 4, 8):
//!   the outstanding weight that asks for one worker more.

use std::sync::atomic::{AtomicBool, AtomicI32, AtomicPtr, AtomicU32, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

type Pop = unsafe extern "win64" fn(*mut u8) -> usize;

const POP: usize = 0x04d9_d9f0;
/// The worker's first look for a job: `call POP`.
const LOOK: usize = 0x0221_c25c;
const LOOK_CODE: [u8; 5] = [0xE8, 0x8F, 0x17, 0xB8, 0x02];
/// `add esi, 0xf; shr esi, 4`: the workers a weight asks for.
const SHARE: usize = 0x04da_420b;
const SHARE_CODE: [u8; 6] = [0x83, 0xC6, 0x0F, 0xC1, 0xEE, 0x04];
/// A ring of a queue: its write and read cursors, and 2048 slots.
const RING: usize = 0x6008;

static POP_AT: AtomicUsize = AtomicUsize::new(0);
static LOOK_US: AtomicU32 = AtomicU32::new(0);

/// A queue and whether a worker looks at it. The title has a few.
#[repr(align(64))]
struct Seat {
    queue: AtomicUsize,
    taken: AtomicBool,
}
static SEATS: [Seat; 16] = [const { Seat { queue: AtomicUsize::new(0), taken: AtomicBool::new(false) } }; 16];

/// The queue's seat if nobody has it, taken.
fn sit(seats: &'static [Seat], queue: usize) -> Option<&'static Seat> {
    let seat = seats.iter().find(|s| {
        let q = s.queue.load(Ordering::Relaxed);
        q == queue || q == 0 && s.queue.compare_exchange(0, queue, Ordering::Relaxed, Ordering::Relaxed).map_or_else(|q| q == queue, |_| true)
    })?;
    (!seat.taken.load(Ordering::Relaxed) && !seat.taken.swap(true, Ordering::Acquire)).then_some(seat)
}

/// Whether a ring of `queue` seems to hold a job: only reads.
///
/// # Safety
/// `queue` is a live queue of the title, or null.
pub(super) unsafe fn holds(queue: *mut u8) -> bool {
    if queue.is_null() {
        return false;
    }
    // SAFETY: the title's own fields: the rings' array at 8, the last ring's
    // index at 0x18; the cursors are aligned and written by locked compares.
    unsafe {
        let top = AtomicI32::from_ptr(queue.add(0x18).cast()).load(Ordering::Relaxed);
        let rings = AtomicPtr::<u8>::from_ptr(queue.add(8).cast()).load(Ordering::Relaxed);
        (0..=top).any(|i| {
            let ring = rings.add(i as usize * RING);
            AtomicU32::from_ptr(ring.cast()).load(Ordering::Relaxed) != AtomicU32::from_ptr(ring.add(4).cast()).load(Ordering::Relaxed)
        })
    }
}

/// The worker's look for a job, `most` long where the queue's seat is free.
/// A look that ends with none leaves the rest to the title: it calls the
/// worker idle and looks again before it sleeps, so no job added meanwhile
/// waits for the next.
///
/// # Safety
/// As `pop`, which takes a job from the live queue it is given.
unsafe fn look(seats: &'static [Seat], queue: *mut u8, pop: Pop, most: Duration) -> usize {
    // SAFETY: the caller's.
    let job = unsafe { pop(queue) };
    if job != 0 {
        return job;
    }
    let Some(seat) = sit(seats, queue as usize) else { return 0 };
    let from = Instant::now();
    let job = loop {
        for _ in 0..16 {
            std::hint::spin_loop();
        }
        // SAFETY: the queue lives as long as its workers; the word that is 0
        // when they are to end (0x20) is the worker's own read.
        unsafe {
            if holds(queue) {
                let job = pop(queue);
                if job != 0 {
                    break job;
                }
            }
            if from.elapsed() >= most || AtomicU32::from_ptr(queue.add(0x20).cast()).load(Ordering::Relaxed) == 0 {
                break 0;
            }
        }
    };
    seat.taken.store(false, Ordering::Release);
    job
}

unsafe extern "win64" fn worker_look(queue: *mut u8) -> usize {
    // SAFETY: published before the call to this went in; the title's pop.
    unsafe {
        let pop: Pop = std::mem::transmute(POP_AT.load(Ordering::Relaxed));
        look(&SEATS, queue, pop, Duration::from_micros(LOOK_US.load(Ordering::Relaxed).into()))
    }
}

/// The code for one worker more at each `share` of weight.
fn share_code(share: u32) -> Option<[u8; 6]> {
    let mut code = SHARE_CODE;
    code[2] = share.checked_sub(1)? as u8;
    code[5] = share.trailing_zeros() as u8;
    (share.is_power_of_two() && share < 16).then_some(code)
}

pub(super) fn wanted() -> bool {
    ["LARP_JOB_LOOK_US", "LARP_JOB_SHARE"].iter().any(|n| std::env::var_os(n).is_some())
}

pub(super) fn install(base: usize) {
    let number = |name| std::env::var(name).ok().and_then(|v| v.trim().parse::<u32>().ok());
    if let Some(us) = number("LARP_JOB_LOOK_US").filter(|&us| us > 0) {
        LOOK_US.store(us.min(1000), Ordering::Relaxed);
        POP_AT.store(base + POP, Ordering::Relaxed);
        // SAFETY: the image was verified by its hash and does not run yet;
        // the hook has the replaced function's signature.
        match unsafe { larp_loader::call_site(base + LOOK, &LOOK_CODE, worker_look as *const () as usize) } {
            Ok(()) => tracing::info!(us, "title: one idle job worker a queue goes on looking (LARP_JOB_LOOK_US)"),
            Err(e) => tracing::warn!("title: job workers' look not patched: {e}"),
        }
    }
    if let Some(share) = number("LARP_JOB_SHARE").filter(|&s| s != 16) {
        let Some(code) = share_code(share) else {
            tracing::warn!(share, "LARP_JOB_SHARE: 1, 2, 4, 8 or 16");
            return;
        };
        // SAFETY: whole instructions of the verified image, not running yet.
        match unsafe { larp_loader::patch(base + SHARE, &SHARE_CODE, &code) } {
            Ok(()) => tracing::info!(share, "title: one job worker for each of this weight (LARP_JOB_SHARE)"),
            Err(e) => tracing::warn!("title: job share not patched: {e}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_call_names_the_pop_and_the_share_keeps_its_instructions() {
        let to = i32::from_le_bytes(LOOK_CODE[1..].try_into().unwrap());
        assert_eq!((LOOK + 5).wrapping_add_signed(to as isize), POP);
        assert_eq!(share_code(8), Some([0x83, 0xC6, 7, 0xC1, 0xEE, 3]));
        assert_eq!(share_code(1), Some([0x83, 0xC6, 0, 0xC1, 0xEE, 0]));
        assert!([0, 3, 16, 32].iter().all(|&s| share_code(s).is_none()));
    }

    /// A queue of one ring, with only the fields read here: jobs are counted,
    /// not kept.
    struct Queue {
        body: Box<[u64; 8]>,
        ring: Box<[u32; 2]>,
    }
    impl Queue {
        fn new() -> Queue {
            let (mut body, mut ring) = (Box::new([0u64; 8]), Box::new([0u32; 2]));
            body[1] = ring.as_mut_ptr() as u64;
            body[4] = 1;
            Queue { body, ring }
        }
        fn at(&mut self) -> usize {
            self.body.as_mut_ptr() as usize
        }
        fn write(&mut self) -> &'static AtomicU32 {
            // SAFETY: the test keeps the queue longer than its threads.
            unsafe { AtomicU32::from_ptr(self.ring.as_mut_ptr()) }
        }
    }

    unsafe extern "win64" fn pop(queue: *mut u8) -> usize {
        // SAFETY: a `Queue` of these tests.
        let ring = unsafe { *queue.add(8).cast::<*mut u32>() };
        let (write, read) = unsafe { (AtomicU32::from_ptr(ring), AtomicU32::from_ptr(ring.add(1))) };
        let taken = read.fetch_update(Ordering::SeqCst, Ordering::SeqCst, |r| (r != write.load(Ordering::SeqCst)).then_some(r + 1));
        taken.map_or(0, |r| r as usize + 1)
    }

    static A: [Seat; 2] = [const { Seat { queue: AtomicUsize::new(0), taken: AtomicBool::new(false) } }; 2];
    static B: [Seat; 2] = [const { Seat { queue: AtomicUsize::new(0), taken: AtomicBool::new(false) } }; 2];

    #[test]
    fn one_looks_the_others_go_and_a_look_ends() {
        let mut q = Queue::new();
        let at = q.at();
        // SAFETY: a live queue, here and below.
        let long = std::thread::spawn(move || unsafe { look(&A, at as *mut u8, pop, Duration::from_secs(20)) });
        while !A[0].taken.load(Ordering::Relaxed) {
            std::thread::yield_now();
        }
        assert_eq!(unsafe { look(&A, at as *mut u8, pop, Duration::from_secs(20)) }, 0);
        q.write().fetch_add(1, Ordering::SeqCst);
        assert_eq!(long.join().unwrap(), 1);
        // The seat is free again: this look sits, and ends with the time.
        assert_eq!(unsafe { look(&A, at as *mut u8, pop, Duration::from_millis(1)) }, 0);
        // Told to end, it goes at once.
        q.body[4] = 0;
        let from = Instant::now();
        assert_eq!(unsafe { look(&A, at as *mut u8, pop, Duration::from_secs(20)) }, 0);
        assert!(from.elapsed() < Duration::from_secs(5));
    }

    #[test]
    fn each_job_is_taken_once_and_the_queue_behind_is_left_to_the_title() {
        let (mut q, mut other) = (Queue::new(), Queue::new());
        q.body[6] = other.at() as u64;
        other.write().fetch_add(1, Ordering::SeqCst);
        let (at, sum) = (q.at(), AtomicUsize::new(0));
        let a = q.write();
        std::thread::scope(|s| {
            for _ in 0..4 {
                s.spawn(|| {
                    while sum.load(Ordering::SeqCst) < 4000 {
                        if unsafe { look(&B, at as *mut u8, pop, Duration::from_micros(50)) } != 0 {
                            sum.fetch_add(1, Ordering::SeqCst);
                        }
                    }
                });
            }
            for i in 0..4000 {
                a.fetch_add(1, Ordering::SeqCst);
                if i % 64 == 0 {
                    std::thread::yield_now();
                }
            }
        });
        assert_eq!(sum.load(Ordering::SeqCst), 4000);
        assert_eq!((other.ring[0], other.ring[1]), (1, 0));
    }
}
