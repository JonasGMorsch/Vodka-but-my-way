//! Who asks for a ray-tracing structure: the title's records of them as they
//! are queued, one line each (with `LARP_RT_BUILD_LOG` above 256; a diagnostic).

use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

/// `4ee12f0(record, geometry, flags, mode, w, x, y, z)`: `push r15; push r14; push r13`.
const QUEUE: usize = 0x4EE_12F0;
const ENTRY: [u8; 6] = [0x41, 0x57, 0x41, 0x56, 0x41, 0x55];
type Queue = unsafe extern "system" fn(*const u8, usize, u32, u32, u32, u32, u32, u32) -> usize;
static ORIGINAL: AtomicUsize = AtomicUsize::new(0);

/// `291a00(scene, item, drawable, level, ...)`, 21 arguments: the record of a drawable's
/// structure, made if there is none. `push rbp; push r15; push r14; push r13`.
const FIND: usize = 0x29_1A00;
const FIND_ENTRY: [u8; 7] = [0x55, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55];
type U = usize;
type Find = unsafe extern "system" fn(U, U, U, U, U, U, U, U, U, U, U, U, U, U, U, U, U, U, U, U, U) -> usize;
static FOUND: AtomicUsize = AtomicUsize::new(0);

/// What the title's own check sees of the prebuilt structures `set` for `index` at `level`.
fn prebuilt(set: usize, index: u32, level: u32) -> String {
    if set == 0 {
        return "none given".into();
    }
    let base = super::TITLE_BASE.load(Relaxed);
    // SAFETY: the title's object, read as its function does.
    let (count, state, table, memory) = unsafe {
        let p = set as *const u8;
        (p.add(0x10).cast::<u16>().read(), p.add(0x12).cast::<u16>().read(), p.add(0x18).cast::<usize>().read(), p.add(0x20).cast::<usize>().read())
    };
    let mut said = format!("set={set:x} count={count} state={state:x} table={table:x} memory={memory:x} index={index} level={level}");
    if state & 6 == 2 && u32::from(count) > index {
        // SAFETY: the title's two getters, with what its function gives them.
        let (has, of) = unsafe {
            let get = |at: usize| std::mem::transmute::<usize, extern "system" fn(usize, u32) -> usize>(base + at)(table, index);
            (get(0x55C_EB10), get(0x55C_EB20) as u32)
        };
        said += &format!(" has={has:x} of={of}");
    }
    said
}

#[allow(clippy::too_many_arguments)]
unsafe extern "system" fn find(
    a: U, b: U, c: U, d: U, e: U, f: U, g: U, h: U, i: U, j: U, k: U, l: U, m: U, n: U, o: U, p: U, q: U, r: U, s: U, t: U, u: U,
) -> usize {
    // SAFETY: set before the detour could be reached; the caller's arguments.
    let record = unsafe { std::mem::transmute::<usize, Find>(FOUND.load(Relaxed))(a, b, c, d, e, f, g, h, i, j, k, l, m, n, o, p, q, r, s, t, u) };
    if record != 0 {
        // SAFETY: the record it answers.
        let word = |at: usize| unsafe { (record as *const u8).add(at).cast::<u64>().read_unaligned() };
        // Each record once in each of its states.
        static SEEN: std::sync::Mutex<Option<std::collections::HashSet<(u64, u64, bool)>>> = std::sync::Mutex::new(None);
        let prebuilt_one = word(0) & 0x200 != 0;
        let new = SEEN.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_default().insert((word(8), word(0x18), prebuilt_one));
        if new {
            let p = if p > 1 << 16 { p } else { 0 };
            tracing::info!(
                "rt find: id={:x} word={:x} dest={:x} second={:x} drawable={c:x} unpacked={prebuilt_one} prebuilt: {}",
                word(8), word(0) as u32, word(0x18), word(0x20), prebuilt(p, q as u32, d as u32)
            );
        }
    }
    record
}

pub(super) fn wanted() -> bool {
    std::env::var("LARP_RT_BUILD_LOG").is_ok_and(|v| v.trim().parse::<u64>().is_ok_and(|n| n > 256))
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn RtlCaptureStackBackTrace(skip: u32, count: u32, frames: *mut usize, hash: *mut u32) -> u16;
}

#[allow(clippy::too_many_arguments)]
unsafe extern "system" fn queue(record: *const u8, geometry: usize, flags: u32, mode: u32, w: u32, x: u32, y: u32, z: u32) -> usize {
    // SAFETY: the title's record, 0x78 bytes; the caller's arguments.
    let word = |at: usize| unsafe { record.add(at).cast::<u64>().read_unaligned() };
    let before = (word(0), word(0x18), word(0x20));
    // SAFETY: set before the detour could be reached.
    let answer = unsafe { std::mem::transmute::<usize, Queue>(ORIGINAL.load(Relaxed))(record, geometry, flags, mode, w, x, y, z) };
    let mut frames = [0usize; 7];
    // SAFETY: as many frames as the array has.
    let n = unsafe { RtlCaptureStackBackTrace(1, 7, frames.as_mut_ptr(), std::ptr::null_mut()) } as usize;
    let base = super::TITLE_BASE.load(Relaxed);
    let by: Vec<String> = frames[..n].iter().map(|f| format!("{:x}", f.wrapping_sub(base))).collect();
    tracing::info!(
        "rt rec: id={:x} word={:x}>{:x} dest={:x}>{:x} second={:x}>{:x} size={:x} mark={:x} flags={flags:x} mode={:x} geometry={geometry:x} by {}",
        word(8), before.0, word(0), before.1, word(0x18), before.2, word(0x20), word(0x30), word(0x40), mode & 0xFF, by.join(" ")
    );
    answer
}

pub(super) fn install(base: usize) {
    if !wanted() {
        return;
    }
    // SAFETY: the image the offsets are for, before the title runs; whole
    // instructions, compared first; the hook has the function's signature.
    match unsafe { larp_loader::detour(base + QUEUE, &ENTRY, &[], queue as *const () as usize, &ORIGINAL) } {
        Ok(()) => tracing::info!("rt rec: the title's structure records are logged (LARP_RT_BUILD_LOG)"),
        Err(e) => tracing::warn!("rt rec: not placed: {e}"),
    }
    // SAFETY: as above.
    if let Err(e) = unsafe { larp_loader::detour(base + FIND, &FIND_ENTRY, &[], find as *const () as usize, &FOUND) } {
        tracing::warn!("rt find: not placed: {e}");
    }
}
