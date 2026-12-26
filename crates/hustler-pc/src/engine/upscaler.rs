//! Who makes the picture as large as the screen: the engine's choice, answered by the renderer.
use std::sync::atomic::{AtomicUsize, Ordering::*};

use larp_game::hooks::Hooks;

static ENGINES: AtomicUsize = AtomicUsize::new(0);

extern "system" fn pick() -> u32 {
    // SAFETY: the function whose place this took.
    let engine: extern "system" fn() -> u32 = unsafe { std::mem::transmute(ENGINES.load(Acquire)) };
    crate::render::upscaler_picked(engine())
}

/// # Safety
/// See [`super::install`].
pub(super) unsafe fn install(base: usize, hooks: &'static Hooks) -> Result<(), String> {
    let mode = super::known(hooks.upscaler_mode, "the choice of the upscaler")?;
    // SAFETY: by contract.
    unsafe { super::before(base, &mode.pick, pick as *const () as usize, &ENGINES, "the choice of the upscaler") }
}
