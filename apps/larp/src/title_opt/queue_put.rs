//! Threads that put into one of the title's queues wait for their turn asleep.
//!
//! After Clancy's `queue_put.rs` (ka1qux/clancy-larp 032c9cd1, GPL-3.0-or-later).
//!
//! The title's put (`0x2425d0`) takes a place with one counter
//! (`queue+0x12`), writes its entry there and opens the places in order with
//! a second one (`queue+0x14`): `lock cmpxchg` again and again, without a
//! pause, until the place before its own is open. If the thread ahead loses
//! its core meanwhile, all behind it burn theirs, and it may not get one back.
//!
//! `LARP_QUEUE_PUT_WAKE=1` (off by default): the wait pauses, then yields,
//! then sleeps until the thread that opens the place before wakes it. Places,
//! order and entries stay the title's.

use std::sync::atomic::{AtomicU16, AtomicU32, Ordering::SeqCst};

/// `push r14; push rsi; push rdi; push rbp; push rbx; sub rsp, 20h`.
const PUT: usize = 0x24_25D0;
const PUT_ENTRY: [u8; 10] = [0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x20];
/// `mov eax, edi; lock cmpxchg [rsi+14h], dx; jne` to its start; then the
/// put's epilogue. `edi` is the place before, `dx` the thread's own.
const WAIT: usize = 0x24_26C3;
const WAIT_CODE: [u8; 10] = [0x89, 0xF8, 0x66, 0xF0, 0x0F, 0xB1, 0x56, 0x14, 0x75, 0xF6];
const EPILOGUE: [u8; 11] = [0x48, 0x83, 0xC4, 0x20, 0x5B, 0x5D, 0x5F, 0x5E, 0x41, 0x5E, 0xC3];

const PAUSES: u32 = 64;
const YIELDS_END: u32 = PAUSES + 16;
/// The longest sleep without a wake (ms), should other code move the counter.
const MOST_MS: u32 = 2;

/// Where threads sleep until a place opens. Queues and places may share one:
/// who is woken looks again.
#[repr(align(64))]
struct Bed {
    woken: AtomicU32,
    sleepers: AtomicU32,
}
static BEDS: [Bed; 256] = [const { Bed { woken: AtomicU32::new(0), sleepers: AtomicU32::new(0) } }; 256];

fn bed(counter: &AtomicU16, place: u16) -> &'static Bed {
    let queue = counter.as_ptr() as usize;
    &BEDS[((queue >> 4) ^ (queue >> 12)).wrapping_add(place.into()) % BEDS.len()]
}

/// Sleeps until `place` is said open, unless it is.
fn sleep(counter: &AtomicU16, place: u16, most_ms: u32) {
    let bed = bed(counter, place);
    // Counted before the look, both in the one order of `SeqCst`: who opens
    // the place sees the sleeper, or the look sees the place open.
    bed.sleepers.fetch_add(1, SeqCst);
    let seen = bed.woken.load(SeqCst);
    if counter.load(SeqCst) != place {
        // SAFETY: two live aligned words of four bytes.
        unsafe { larp_gpu::fence::wait_on_address(bed.woken.as_ptr().cast(), (&raw const seen).cast(), 4, most_ms) };
    }
    bed.sleepers.fetch_sub(1, SeqCst);
}

fn open(counter: &AtomicU16, before: u16, own: u16, most_ms: u32) {
    let mut turn = 0;
    while counter.compare_exchange(before, own, SeqCst, SeqCst).is_err() {
        match turn {
            0..PAUSES => std::hint::spin_loop(),
            PAUSES..YIELDS_END => std::thread::yield_now(),
            _ => sleep(counter, before, most_ms),
        }
        turn = turn.saturating_add(1);
    }
    let bed = bed(counter, own);
    if bed.sleepers.load(SeqCst) != 0 {
        bed.woken.fetch_add(1, SeqCst);
        larp_gpu::fence::wake_address(bed.woken.as_ptr().cast());
    }
}

extern "system" fn open_in_turn(counter: usize, before: u32, own: u32) {
    // SAFETY: the queue's counter, which the title changes with locked
    // exchanges of two bytes.
    open(unsafe { &*(counter as *const AtomicU16) }, before as u16, own as u16, MOST_MS);
}

/// Calls [`open_in_turn`] with the wait's registers and leaves `eax` as the
/// wait does. The put pops its registers and returns right after.
fn stub() -> Vec<u8> {
    let mut code = vec![
        0x44, 0x0F, 0xB7, 0xC2, // movzx r8d, dx
        0x0F, 0xB7, 0xD7, // movzx edx, di
        0x48, 0x8D, 0x4E, 0x14, // lea rcx, [rsi+14h]
        0x48, 0x83, 0xEC, 0x28, // sub rsp, 28h
        0x48, 0xB8, // mov rax, open_in_turn
    ];
    code.extend_from_slice(&(open_in_turn as *const () as u64).to_le_bytes());
    code.extend_from_slice(&[
        0xFF, 0xD0, // call rax
        0x48, 0x83, 0xC4, 0x28, // add rsp, 28h
        0x89, 0xF8, // mov eax, edi
        0xC3, // ret
    ]);
    code
}

pub(super) fn wanted() -> bool {
    std::env::var("LARP_QUEUE_PUT_WAKE").is_ok_and(|v| v.trim() == "1")
}

pub(super) fn install(base: usize) {
    if !wanted() {
        return;
    }
    for (at, code) in [(PUT, &PUT_ENTRY[..]), (WAIT + WAIT_CODE.len(), &EPILOGUE[..])] {
        // SAFETY: code of the image verified by its hash; only read.
        if unsafe { std::slice::from_raw_parts((base + at) as *const u8, code.len()) } != code {
            tracing::warn!("title: other code at {at:#x}, the queues' wait is left as it is");
            return;
        }
    }
    // SAFETY: whole instructions of the verified image, entered at their
    // first, not running yet; the stub does the same exchange.
    match unsafe { larp_loader::call_stub(base + WAIT, &WAIT_CODE, &stub()) } {
        Ok(()) => tracing::info!("title: a thread waits asleep for its turn to put into a queue (LARP_QUEUE_PUT_WAKE)"),
        Err(e) => tracing::warn!("title: the queues' wait not patched: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places_open_in_order_and_past_the_counter_s_end() {
        let (taken, opened) = (AtomicU16::new(u16::MAX - 1000), AtomicU16::new(u16::MAX - 1000));
        std::thread::scope(|s| {
            for t in 0..8u32 {
                let (taken, opened) = (&taken, &opened);
                s.spawn(move || {
                    for i in 0..500u32 {
                        let before = taken.fetch_add(1, SeqCst);
                        (0..if (i + t) % 16 == 0 { 20_000 } else { 100 }).for_each(|_| std::hint::spin_loop());
                        open_in_turn(opened.as_ptr() as usize, before.into(), before.wrapping_add(1).into());
                    }
                });
            }
        });
        assert_eq!(opened.load(SeqCst), (u16::MAX - 1000).wrapping_add(4000));
    }

    #[test]
    fn the_opener_wakes_the_sleeper_not_the_clock() {
        let counter = AtomicU16::new(100);
        let from = std::time::Instant::now();
        std::thread::scope(|s| {
            for before in 0..8 {
                let counter = &counter;
                s.spawn(move || open(counter, before, before + 1, 60_000));
            }
            while (0..8).map(|p| bed(&counter, p).sleepers.load(SeqCst)).sum::<u32>() < 8 {
                std::thread::yield_now();
            }
            counter.store(0, SeqCst);
            let first = bed(&counter, 0);
            first.woken.fetch_add(1, SeqCst);
            larp_gpu::fence::wake_address(first.woken.as_ptr().cast());
        });
        assert_eq!(counter.load(SeqCst), 8);
        assert!(from.elapsed().as_secs() < 30);
    }
}
