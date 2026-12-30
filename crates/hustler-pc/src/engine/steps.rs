//! Where the engine takes the time of its frame ([`crate::render::steps`]).
use larp_game::hooks::{Function, Hooks};

use crate::render::steps;

/// The engine's timer: once a frame it reads the counter, and the seconds since the last time go to all its clocks alike, 1/15 at the most. (+0x2226040 is one
/// clock. Nothing evens the number out: what it is, everything moves by.)
const TIMER: Function = Function { rva: 0x222_64D0, entry: &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x70], rip_relative: &[] };
/// The counter as the timer read it last. Only the timer reads it, and what makes it at the start.
const LAST: usize = 0x744_6270;

/// # Safety
/// See [`super::install`].
pub(super) unsafe fn install(base: usize, hooks: &Hooks) -> Result<(), String> {
    // (A build there is no tick of is one nobody has looked at for this either.)
    super::known(hooks.ingame_tick, "the game's timer")?;
    steps::LAST.store(base + LAST, std::sync::atomic::Ordering::Release);
    // SAFETY: the caller's; it takes nothing and gives nothing.
    unsafe { super::before(base, &TIMER, steps::timer as *const () as usize, &steps::TIMER, "the game's timer") }
}
