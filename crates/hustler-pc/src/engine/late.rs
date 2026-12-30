//! Where the engine's tick begins ([`crate::render::late`]).
use larp_game::hooks::Hooks;

use crate::render::late;

/// # Safety
/// See [`super::install`].
pub(super) unsafe fn install(base: usize, hooks: &Hooks) -> Result<(), String> {
    let tick = super::known(hooks.ingame_tick, "the game's tick")?;
    // SAFETY: the caller's; it has this signature.
    unsafe { super::before(base, &tick, late::tick as *const () as usize, &late::TICK, "the game's tick") }
}
