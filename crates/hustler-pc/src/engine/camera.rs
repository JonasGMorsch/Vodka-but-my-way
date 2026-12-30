//! Where the engine says which camera a frame is drawn with ([`crate::render::steps::camera`]). For measuring only: without `LARP_PC_TICKS_FILE` nothing is
//! changed.
use larp_game::hooks::{Function, Hooks};

use crate::render::{late, steps};

/// The copy of a camera, `(to, from)`. `camManager::CommitRenderedFrame` (+0xF51CB0) keeps the frame's with it, at [`steps::KEPT`]. (Not at the entry of that
/// one: VIrage 1.0.0 puts its own there, and refuses to fly where somebody else did. What it wrote is in what is copied here.)
const COPIES: Function = Function { rva: 0x53A_F8B0, entry: &[0x48, 0x83, 0xEC, 0x78, 0xC5, 0x78, 0x29, 0x64, 0x24, 0x60], rip_relative: &[] };

/// # Safety
/// See [`super::install`].
pub(super) unsafe fn install(base: usize, hooks: &Hooks) -> Result<(), String> {
    super::known(hooks.ingame_tick, "the frame's camera")?;
    if !late::noting() {
        return Ok(());
    }
    steps::KEPT_AT.store(base + steps::KEPT, std::sync::atomic::Ordering::Release);
    // SAFETY: the caller's; two pointers, and what it gives is handed on.
    unsafe { super::before(base, &COPIES, steps::camera as *const () as usize, &steps::COPIES, "the frame's camera") }
}
