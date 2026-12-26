//! The presents of Intel's frame generation, a step apart.
//!
//! Its library presents by itself, from a thread of its own: the generated picture once that is made, the engine's half a frame after our present. While
//! the card is busy with the next frame the generated one takes nearly that long, and both came at once (measured with a busy card: 2 and 18 ms apart in
//! turn). The library has no word in that and shows its chain to nobody. So DXGI's own present, which it calls in the end, is watched where all chains
//! of the process have it (their class's table), and a present that comes too early waits there for its time. Without a step ([`every`]) all go as they
//! come, those of other chains and of our own among them.
//!
//! `LARP_XESS_AS_IT_COMES=1`: nothing is watched.
use std::ffi::c_void;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use windows::Win32::System::Memory::{PAGE_PROTECTION_FLAGS, PAGE_READWRITE, VirtualProtect};

use super::*;

/// Nanoseconds from picture to picture (0: as they come).
static STEP: AtomicU64 = AtomicU64::new(0);
static LAST: Mutex<Option<Instant>> = Mutex::new(None);
/// What stood in the table: `IDXGISwapChain::Present` and `IDXGISwapChain1::Present1`, at [`PLACES`].
static BEFORE: [AtomicUsize; 2] = [const { AtomicUsize::new(0) }; 2];
const PLACES: [usize; 2] = [8, 22];
/// `DXGI_PRESENT_TEST`: nothing is shown.
const ONLY_ASKS: u32 = 1;

/// From here on the pictures are at least so far apart. (A little less than the step they are to have: being late once does not stay.)
pub(super) fn every(step: Duration) {
    STEP.store((step.as_nanos() as u64).saturating_mul(15) / 16, Relaxed);
}

/// They go as they come again.
pub(super) fn as_they_come() {
    STEP.store(0, Relaxed);
    *lock(&LAST) = None;
}

fn hold(flags: u32) {
    let step = Duration::from_nanos(STEP.load(Relaxed));
    if step.is_zero() || flags & ONLY_ASKS != 0 {
        return;
    }
    let mut last = lock(&LAST);
    if let Some(then) = last.map(|last| last + step) {
        paced::sleep_until(then);
    }
    *last = Some(Instant::now());
}

unsafe extern "system" fn present(this: *mut c_void, interval: u32, flags: u32) -> i32 {
    hold(flags);
    // SAFETY: what stood in this place, which has this function's type; the caller's arguments.
    unsafe {
        let before: unsafe extern "system" fn(*mut c_void, u32, u32) -> i32 = std::mem::transmute(BEFORE[0].load(Relaxed));
        before(this, interval, flags)
    }
}

unsafe extern "system" fn present1(this: *mut c_void, interval: u32, flags: u32, more: *const c_void) -> i32 {
    hold(flags);
    // SAFETY: as above.
    unsafe {
        let before: unsafe extern "system" fn(*mut c_void, u32, u32, *const c_void) -> i32 = std::mem::transmute(BEFORE[1].load(Relaxed));
        before(this, interval, flags, more)
    }
}

/// Watches the presents from here on, for the rest of the run.
pub(super) fn watch(factory: &IDXGIFactory5, device: &ID3D12Device) -> Result<(), String> {
    static DONE: OnceLock<Result<(), String>> = OnceLock::new();
    DONE.get_or_init(|| put(factory, device)).clone()
}

fn put(factory: &IDXGIFactory5, device: &ID3D12Device) -> Result<(), String> {
    if on("LARP_XESS_AS_IT_COMES") {
        return Ok(());
    }
    let desc = DXGI_SWAP_CHAIN_DESC1 {
        Width: 8,
        Height: 8,
        Format: DXGI_FORMAT_R8G8B8A8_UNORM,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
        BufferCount: 2,
        SwapEffect: DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
        ..Default::default()
    };
    // SAFETY: a chain without a window, only for its class's table; that stays as long as DXGI does. A place in it is written as a whole, with a function of
    // the type it has, and what stood there is known before.
    unsafe {
        // (A queue of its own: a chain of DXGI's wants a graphics one, which the shown pictures' need not be.)
        let queue: ID3D12CommandQueue = device.CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC::default()).map_err(err("a queue to see DXGI's presents by"))?;
        let chain = factory.CreateSwapChainForComposition(&queue, &desc, None).map_err(err("a chain to see DXGI's presents by"))?;
        let table = *chain.as_raw().cast::<*mut usize>();
        for (i, ours) in [present as *const () as usize, present1 as *const () as usize].into_iter().enumerate() {
            let place = table.add(PLACES[i]);
            let mut was = PAGE_PROTECTION_FLAGS(0);
            VirtualProtect(place.cast(), 8, PAGE_READWRITE, &mut was).map_err(err("DXGI's presents"))?;
            BEFORE[i].store(place.read(), Relaxed);
            place.write_volatile(ours);
            let _ = VirtualProtect(place.cast(), 8, was, &mut was);
        }
    }
    Ok(())
}
