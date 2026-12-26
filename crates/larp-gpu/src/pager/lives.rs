//! `LARP_READ_LOG=<file>`: beside the storage requests (`<file>`), the life
//! of streamed memory in `<file>.lives`, for finding what is loaded, thrown
//! out and loaded again (`victory-cache/scripts/lives.py`). Times are ms of
//! the system's clock. Lines:
//! - `a <ms> <address> <bytes> <used> <budget>`: a map of 64 KiB or more
//!   handed out (its first large chunk's address, all chunks' bytes);
//! - `f <ms> <address> <bytes> <frames>`: one given back, with the calls
//!   that led to it;
//! - `r <ms> <bytes>`: one refused;
//! - `c <ms> <used> <budget> <starved> <ten uses> <ten budgets>`: the pool
//!   and the texture categories, every 100 ms;
//! - `v <ms> <most> <share> <kept> <five counts> <two on the way> <three
//!   flags>`: the traffic's memory (vehicles 0 and 1, people 2 and 3, props):
//!   the most in all, the vehicles' share (its bits), what is kept back, then
//!   over the whole, vehicles fit, people fit.
//!
//! `LARP_TRAFFIC_MB=<MB>` holds the most at that value (a trial).

use std::io::Write;

use larp_core::sync::{Mutex, OnceLock};

use super::{CATEGORIES, chunk, title};

type Out = Mutex<std::io::BufWriter<std::fs::File>>;

fn out() -> Option<&'static Out> {
    static OUT: OnceLock<Option<Out>> = OnceLock::new();
    OUT.get_or_init(|| {
        let mut path = std::env::var_os("LARP_READ_LOG")?;
        path.push(".lives");
        Some(Mutex::new(std::io::BufWriter::with_capacity(1 << 20, std::fs::File::create(path).ok()?)))
    })
    .as_ref()
}

fn ms() -> u128 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis())
}

fn say(out: &Out, line: std::fmt::Arguments<'_>) {
    let _ = writeln!(out.lock().unwrap_or_else(|e| e.into_inner()), "{line}");
}

/// The first large chunk's address and all chunks' bytes; `None`: a small map.
///
/// # Safety
/// `map` is a resource map as the title's pager takes it.
unsafe fn of(map: *mut u8) -> Option<(u64, u64)> {
    // SAFETY: the map's header and chunks, by the contract.
    unsafe {
        let n = usize::from(map.read()) + usize::from(map.add(1).read());
        let (mut at, mut most, mut all) = (0, 0, 0);
        for i in 0..n {
            let (a, s) = (chunk(map, i).add(1).read_unaligned(), chunk(map, i).add(2).read_unaligned());
            all += s;
            if s > most {
                (at, most) = (a, s);
            }
        }
        (all >= 64 << 10).then_some((at, all))
    }
}

/// # Safety
/// As [`of`].
pub(super) unsafe fn handed(map: *mut u8, done: bool) {
    let Some(out) = out() else { return };
    // SAFETY: the caller's map.
    let Some((at, bytes)) = (unsafe { of(map) }) else { return };
    if done {
        let (used, budget) = super::title_use();
        say(out, format_args!("a {} {at:x} {bytes} {used} {budget}", ms()));
    } else {
        say(out, format_args!("r {} {bytes}", ms()));
    }
}

/// # Safety
/// As [`of`].
pub(super) unsafe fn given_back(map: *mut u8) {
    use windows_sys::Win32::System::Diagnostics::Debug::RtlCaptureStackBackTrace;
    let Some(out) = out() else { return };
    // SAFETY: the caller's map.
    let Some((at, bytes)) = (unsafe { of(map) }) else { return };
    let mut frames = [std::ptr::null_mut(); 24];
    // SAFETY: as many frames as the array has.
    let n = unsafe { RtlCaptureStackBackTrace(1, 24, frames.as_mut_ptr(), std::ptr::null_mut()) } as usize;
    let chain: Vec<String> = frames[..n].iter().map(|f| format!("{:x}", *f as usize)).collect();
    say(out, format_args!("f {} {at:x} {bytes} {}", ms(), chain.join(" ")));
}

/// The figures of the pool and the categories, ten times a second.
pub(super) fn watch() {
    let Some(out) = out() else { return };
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let _ = std::thread::Builder::new().name("larp-lives".into()).spawn(move || {
            let t = title();
            // The uses lie 0xC0 past the pool's budget (`4fd51b0(i)` reads them).
            let uses = t.budget + 0xC0;
            let base = t.used - 0x98D_26D8;
            let most = std::env::var("LARP_TRAFFIC_MB").ok().and_then(|v| v.trim().parse::<u32>().ok());
            loop {
                std::thread::sleep(std::time::Duration::from_millis(100));
                let (used, budget) = super::title_use();
                // SAFETY: the title's counters, eight bytes each in its image.
                let ten = |at: usize| unsafe {
                    (0..CATEGORIES).map(|i| ((at + i * 8) as *const u64).read_volatile().to_string()).collect::<Vec<_>>()
                };
                // SAFETY: the title's flag, a byte in its image.
                let starved = unsafe { (t.starved as *const u8).read_volatile() };
                let (uses, budgets) = (ten(uses), ten(t.categories));
                say(out, format_args!("c {} {used} {budget} {starved} {} {}", ms(), uses.join(" "), budgets.join(" ")));
                if let Some(mb) = most.filter(|mb| (1..2048).contains(mb)) {
                    // SAFETY: the title's u32, written by its own settings.
                    unsafe { ((base + 0x6C0_4F58) as *mut u32).write_volatile(mb << 20) };
                }
                let words = [
                    0x6C0_4F58, 0x6C0_4F5C, 0x926_5358, 0x926_5380, 0x926_5384, 0x926_5388, 0x926_538C, 0x926_5390, 0x751_A590,
                    0x751_A594,
                ]
                // SAFETY: the title's u32s in its image.
                .map(|r| unsafe { ((base + r) as *const u32).read_volatile() }.to_string());
                // SAFETY: the title's flags, bytes in its image.
                let flags = [0x9DF_79E0, 0x6D3_0FED, 0x6D3_0FEE].map(|r| unsafe { ((base + r) as *const u8).read_volatile() }.to_string());
                say(out, format_args!("v {} {} {}", ms(), words.join(" "), flags.join(" ")));
                let _ = out.lock().unwrap_or_else(|e| e.into_inner()).flush();
            }
        });
    });
}
