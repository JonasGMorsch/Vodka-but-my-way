//! Which of the title's jobs hold its frame (`LARP_JOB_LOG=<file>`).
//!
//! Notes each job its workers run (`221c29a`: from, to, the job, its
//! function), each job put into a queue (`4da41a0`) and each wait of the
//! main thread for a graph of them (`5098940`), for `LARP_JOB_LOG_FOR`
//! seconds (8) from `LARP_JOB_LOG_AT` seconds (75) after the start, then
//! writes them to the file. `victory-cache/scripts/job_path.py` reads it.
//!
//! The file: `u64` ticks a second, `u64` image base, `u64` threads; for each
//! thread `u64` id, `u64` notes, and the notes, oldest first ([`Note`]).

use std::cell::Cell;
use std::io::Write;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Note {
    /// Ticks: a job's or a wait's beginning and end; when a job was put.
    from: u64,
    to: u64,
    /// The job, or the graph waited for.
    what: u64,
    /// The job's function; who waits (a return address).
    code: u64,
    /// The function the title's wrapper calls (0: no wrapper known).
    inner: u64,
    /// 0 run, 1 put, 2 wait; the job's queue << 8, priority << 16, weight
    /// << 24, dependents << 32.
    kind: u64,
}

/// Marks a function that a job runs a part of a loop with.
const LOOP: usize = 1 << 63;

/// Notes a thread can take.
const ROOM: usize = 1 << 19;

struct Notes {
    thread: u32,
    /// How many of the notes are written.
    count: AtomicUsize,
    at: *mut Note,
}
// SAFETY: only its thread writes notes; the reader reads those counted.
unsafe impl Send for Notes {}
unsafe impl Sync for Notes {}

static ON: AtomicBool = AtomicBool::new(false);
static ALL: Mutex<Vec<&'static Notes>> = Mutex::new(Vec::new());
static PUT_AS_WAS: AtomicUsize = AtomicUsize::new(0);
static WAIT_AS_WAS: AtomicUsize = AtomicUsize::new(0);
static BASE: AtomicUsize = AtomicUsize::new(0);

thread_local! {
    static MINE: Cell<Option<&'static Notes>> = const { Cell::new(None) };
}

fn ticks() -> u64 {
    // SAFETY: always there on x86-64.
    unsafe { core::arch::x86_64::_rdtsc() }
}

fn note(note: Note) {
    let mine = MINE.get().unwrap_or_else(|| {
        let mut room = std::mem::ManuallyDrop::new(Vec::<Note>::with_capacity(ROOM));
        let thread: u32;
        // SAFETY: the thread's own block: its id.
        unsafe { core::arch::asm!("mov {0:e}, gs:[0x48]", out(reg) thread, options(nostack, readonly)) };
        let mine: &'static Notes = Box::leak(Box::new(Notes { thread, count: AtomicUsize::new(0), at: room.as_mut_ptr() }));
        ALL.lock().unwrap_or_else(|e| e.into_inner()).push(mine);
        MINE.set(Some(mine));
        mine
    });
    let n = mine.count.load(Ordering::Relaxed);
    if n < ROOM {
        // SAFETY: room for `ROOM`, and only this thread writes.
        unsafe { mine.at.add(n).write(note) };
        mine.count.store(n + 1, Ordering::Release);
    }
}

/// The job's fields: its function, what a known wrapper calls, and its bytes.
///
/// # Safety
/// `job` is a job of the title about to run or to be put.
unsafe fn fields(job: usize) -> (u64, u64, u64) {
    // SAFETY: the title's own fields, read as its worker and its wrappers do.
    unsafe {
        let long = |at: usize| (at as *const usize).read_unaligned();
        let byte = |at: usize| u64::from((at as *const u8).read());
        let code = long(job);
        let inner = match code.wrapping_sub(BASE.load(Ordering::Relaxed)) {
            0x2570310 => {
                let held = long(job + 0x18);
                match long(held + 0x30) {
                    // (Calls what the closure behind it holds: part of a loop.)
                    f if f == BASE.load(Ordering::Relaxed) + 0x5129810 => long(((held + 15) & !15) + 8) | LOOP,
                    f => f,
                }
            }
            // (`63cd0`: the node of a graph this job lies in at 0x68.)
            0x4eaa040 => long(job - 0x18),
            0x256fa70 => long(long(job + 0x18) + 0xb0),
            _ => 0,
        };
        let kind = byte(job + 0xb) << 8 | byte(job + 0xc) << 16 | byte(job + 0xd) << 24 | byte(job + 0xa) << 32;
        (code as u64, inner as u64, kind)
    }
}

/// In place of the worker's `call [job]`.
pub(super) unsafe extern "win64" fn larp_job_log_run(job: usize) -> u8 {
    // SAFETY: as the title's worker calls it.
    unsafe {
        let run: unsafe extern "win64" fn(usize) -> u8 = std::mem::transmute((job as *const usize).read());
        let ordered = super::job_order::on();
        if !ON.load(Ordering::Relaxed) {
            if !ordered {
                return run(job);
            }
            let (code, inner, _) = fields(job);
            return super::job_order::run(job, code, inner, ticks, || run(job));
        }
        // (Before: a job that has run may be another one by now.)
        let (code, inner, kind) = fields(job);
        let from = ticks();
        let done = if ordered { super::job_order::run(job, code, inner, ticks, || run(job)) } else { run(job) };
        note(Note { from, to: ticks(), what: job as u64, code, inner, kind });
        done
    }
}

unsafe extern "win64" fn put(queue: usize, job: usize) -> usize {
    // SAFETY: as the title calls it.
    unsafe {
        let (mut queue, mut asleep) = (queue, 0);
        let (noted, ordered) = (ON.load(Ordering::Relaxed), super::job_order::on());
        if noted || ordered {
            let (code, inner, kind) = fields(job);
            let now = ticks();
            if ordered {
                (queue, asleep) = super::job_order::put(queue, job, code, inner, now);
            }
            if noted {
                note(Note { from: now, to: queue as u64, what: job as u64, code, inner, kind: kind | 1 });
            }
        }
        let was: unsafe extern "win64" fn(usize, usize) -> usize = std::mem::transmute(PUT_AS_WAS.load(Ordering::Relaxed));
        let done = was(queue, job);
        if asleep != 0 {
            super::job_order::wake(asleep);
        }
        done
    }
}

unsafe extern "win64" fn larp_job_log_wait(graph: usize, back: usize) -> usize {
    // SAFETY: as the title calls it.
    unsafe {
        let was: unsafe extern "win64" fn(usize) -> usize = std::mem::transmute(WAIT_AS_WAS.load(Ordering::Relaxed));
        let from = ticks();
        let got = was(graph);
        if super::job_order::on() {
            super::job_order::waited(from, ticks(), back);
        }
        if ON.load(Ordering::Relaxed) {
            note(Note { from, to: ticks(), what: graph as u64, code: back as u64, inner: 0, kind: 2 });
        }
        got
    }
}

core::arch::global_asm!(
    r"
    .text
    .globl larp_job_log_call
    .globl larp_job_log_call_end
larp_job_log_call:
    sub rsp, 0x28
    movabs rax, offset {run}
    call rax
    add rsp, 0x28
    mov r14d, r13d
    ret
larp_job_log_call_end:

    .globl larp_job_log_waited
larp_job_log_waited:
    mov rdx, [rsp]
    jmp {wait}
    ",
    run = sym larp_job_log_run,
    wait = sym larp_job_log_wait,
);

unsafe extern "C" {
    static larp_job_log_call: u8;
    static larp_job_log_call_end: u8;
    static larp_job_log_waited: u8;
}

fn number(name: &str, or: u64) -> u64 {
    std::env::var(name).ok().and_then(|v| v.trim().parse().ok()).unwrap_or(or)
}

pub(super) fn wanted() -> bool {
    std::env::var_os("LARP_JOB_LOG").is_some() || super::job_order::wanted()
}

pub(super) fn install(base: usize) {
    if !wanted() {
        return;
    }
    BASE.store(base, Ordering::Relaxed);
    let (from, to) = (&raw const larp_job_log_call, &raw const larp_job_log_call_end);
    // SAFETY: whole instructions of the verified image, which does not run
    // yet; the stub does what the five bytes did: `call [rbx]` with the job
    // in `rcx`, and `mov r14d, r13d`.
    let placed = unsafe {
        larp_loader::call_stub(
            base + 0x221c29a,
            &[0xff, 0x13, 0x45, 0x89, 0xee],
            std::slice::from_raw_parts(from, to.addr() - from.addr()),
        )
        // movzx eax, [rdx + 0xc]; imul rax, rax, 0x6008
        .and_then(|()| {
            larp_loader::detour(
                base + 0x4da41a0,
                &[0x0f, 0xb6, 0x42, 0x0c, 0x48, 0x69, 0xc0, 0x08, 0x60, 0x00, 0x00],
                &[],
                put as *const () as usize,
                &PUT_AS_WAS,
            )
        })
        // push rsi; sub rsp, 0x20; mov eax, [rcx + 0x48]
        .and_then(|()| {
            larp_loader::detour(
                base + 0x5098940,
                &[0x56, 0x48, 0x83, 0xec, 0x20, 0x8b, 0x41, 0x48],
                &[],
                &raw const larp_job_log_waited as usize,
                &WAIT_AS_WAS,
            )
        })
    };
    if let Err(e) = placed {
        tracing::warn!("job log not placed: {e}");
        return;
    }
    super::job_order::begin(base, ticks());
    let Some(file) = std::env::var_os("LARP_JOB_LOG") else { return };
    tracing::info!("title: its jobs are noted (LARP_JOB_LOG)");
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(number("LARP_JOB_LOG_AT", 75)));
        let (at, t) = (Instant::now(), ticks());
        ON.store(true, Ordering::Release);
        std::thread::sleep(Duration::from_secs(number("LARP_JOB_LOG_FOR", 8)));
        ON.store(false, Ordering::Release);
        let second = ((ticks() - t) as f64 / at.elapsed().as_secs_f64()) as u64;
        // (Who was in the middle of a note has ended it by then.)
        std::thread::sleep(Duration::from_secs(1));
        match write(&file, second, base) {
            Ok(n) => tracing::info!(notes = n, "title: its jobs are written (LARP_JOB_LOG)"),
            Err(e) => tracing::warn!("job log not written: {e}"),
        }
    });
}

fn write(file: &std::ffi::OsStr, second: u64, base: usize) -> std::io::Result<usize> {
    let all = ALL.lock().unwrap_or_else(|e| e.into_inner());
    let mut out = std::io::BufWriter::with_capacity(1 << 20, std::fs::File::create(file)?);
    let mut total = 0;
    for v in [second, base as u64, all.len() as u64] {
        out.write_all(&v.to_le_bytes())?;
    }
    for t in all.iter() {
        let n = t.count.load(Ordering::Acquire);
        total += n;
        out.write_all(&u64::from(t.thread).to_le_bytes())?;
        out.write_all(&(n as u64).to_le_bytes())?;
        // SAFETY: `n` notes are written, and none is written again.
        out.write_all(unsafe { std::slice::from_raw_parts(t.at.cast::<u8>(), n * size_of::<Note>()) })?;
    }
    out.flush()?;
    Ok(total)
}
