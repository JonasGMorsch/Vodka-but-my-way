//! Where the engine says which camera a frame is drawn with ([`crate::render::steps::camera`]). For measuring only: without `LARP_PC_TICKS_FILE` nothing is
//! changed.
use larp_game::hooks::{Function, Hooks};

use crate::render::{late, steps};

/// `camManager::CommitRenderedFrame(camFrame*)`, once a frame. (Found by VIrage, `docs/ARCHITECTURE.md` of its 1.0.0.)
const COMMITS: Function = Function { rva: 0xF5_1CB0, entry: &[0x56, 0x57, 0x48, 0x81, 0xEC, 0xF8, 0, 0, 0], rip_relative: &[] };

/// # Safety
/// See [`super::install`].
pub(super) unsafe fn install(base: usize, hooks: &Hooks) -> Result<(), String> {
    super::known(hooks.ingame_tick, "the frame's camera")?;
    if !late::noting() {
        return Ok(());
    }
    // SAFETY: the caller's; one pointer, and what it gives is handed on.
    unsafe { super::before(base, &COMMITS, steps::camera as *const () as usize, &steps::COMMITS, "the frame's camera") }
}
