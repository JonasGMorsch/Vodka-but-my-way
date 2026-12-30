//! What is changed in the engine itself, apart from the functions that reached for the console (those are [`crate::render`]'s, [`crate::system`]'s
//! and the sound's): mistakes of its own that a PC brings out, sizes it has for one screen only, and what the player's settings ask of it.
//!
//! All of it is of one build of the game. Every change compares the bytes it replaces first; one that does not fit stops the start, for then the
//! program is not the one these tables are of.
use std::sync::atomic::AtomicUsize;

use larp_game::hooks::{Function, Hooks};

mod aim;
pub(crate) mod bones;
pub mod budget;
pub mod crowds;
pub mod effects;
pub mod first_person;
mod glass;
pub(crate) mod jobs;
#[cfg(test)]
mod mapped;
mod near_far;
pub(crate) mod order;
mod phase_room;
mod queue_put;
pub mod rain;
mod rain_range;
mod ranges;
mod records;
mod reflection_tiles;
pub(crate) mod reflections;
pub mod scene_queue;
mod small;
pub mod sun;
mod tables;
mod textures;
pub mod threads;
mod trees;
mod unheld;
pub mod view_angle;
mod watchdog;
mod water_order;
mod weather;

pub use small::leave_out_levels;

/// Where the engine has its functions and data.
pub fn places() -> Result<&'static Hooks, String> {
    larp_game::hooks::hooks(crate::title::BUILD).ok_or_else(|| "the engine: no table for this build of the game".into())
}

/// What a table must have for this build.
fn known<T>(entry: Option<T>, what: &str) -> Result<T, String> {
    entry.ok_or_else(|| format!("the engine: {what} is not in the table for this build"))
}

/// Puts `ours` before a function of the engine's, which can be called through `original` from then on.
///
/// # Safety
/// `f` is of the program mapped at `base`, of which nothing runs yet, and `ours` has the function's signature.
unsafe fn before(base: usize, f: &Function, ours: usize, original: &AtomicUsize, what: &str) -> Result<(), String> {
    // SAFETY: by contract; the bytes are compared.
    unsafe { larp_loader::detour(base + f.rva, f.entry, f.rip_relative, ours, original) }.map_err(|e| format!("the engine: {what} at +{:#x}: {e}", f.rva))
}

/// Changes some bytes of the engine's code.
///
/// # Safety
/// `rva` is in the program mapped at `base`, and nobody runs that code now.
unsafe fn change(base: usize, rva: usize, old: &[u8], new: &[u8], what: &str) -> Result<(), String> {
    // SAFETY: by contract; the bytes are compared.
    unsafe { larp_loader::patch(base + rva, old, new) }.map_err(|e| format!("the engine: {what} at +{rva:#x}: {e}"))
}

/// The calling thread's block of the program's thread-local data (nought: it has none).
pub(crate) fn thread_block() -> usize {
    let array: usize;
    // SAFETY: the thread's own pointer to its array of blocks.
    unsafe { std::arch::asm!("mov {}, gs:[0x58]", out(reg) array, options(nostack, readonly, preserves_flags)) };
    match larp_loader::title_tls_index() {
        // SAFETY: the array has a place for every module with such data.
        Some(slot) if array != 0 => unsafe { ((array + slot as usize * 8) as *const usize).read() },
        _ => 0,
    }
}

/// Puts all of them in place.
///
/// # Safety
/// The program of this build ([`crate::title::BUILD`]) is mapped at `base` and nothing of it runs yet; the settings are loaded.
pub unsafe fn install(base: usize) -> Result<(), String> {
    let hooks = places()?;
    // SAFETY: by contract.
    unsafe {
        ranges::install(base, hooks)?;
        tables::install(base, hooks)?;
        textures::install(base)?;
        small::install(base, hooks)?;
        jobs::install(base)?;
        bones::install(base)?;
        // (Without it the engine is what it was: that is no reason not to start.)
        if let Err(why) = records::install(base) {
            tracing::warn!(why, "the engine: its records of draws are left as they are");
        }
        order::install(base, hooks)?;
        effects::install(base)?;
        first_person::install(base, hooks)?;
        view_angle::install(base)?;
        crowds::install(base, hooks)?;
        rain_range::install(base, hooks)?;
        reflections::install(base)?;
        reflection_tiles::install(base, hooks)?;
        sun::install(base)?;
        trees::install(base);
        // (Fidelity's, `5352069` and `2e9d1d2`: each looks at all it rests on before it changes anything, and the engine does without it.)
        for (what, done) in [
            ("ripples", water_order::install(base)),
            ("the area of full detail", near_far::install(base)),
            ("glass", glass::install(base)),
            ("a view's list", unheld::install(base, hooks)),
            ("its watchdog", watchdog::install(base)),
            ("aiming", aim::install(base)),
            // (Clancy's, 2.1.)
            ("a queue's put", queue_put::install(base)),
            ("the count of what is drawn", scene_queue::install(base)),
            ("the room for recording jobs", phase_room::install(base)),
        ] {
            if let Err(why) = done {
                tracing::warn!(why, "the engine: {what} is left as it is");
            }
        }
    }
    // (The first only if it is asked for: `LARP_WEATHER_FIX=1`. The other does what the setting `rain` says.)
    weather::install(base);
    rain::install(base, weather::installed());
    tracing::info!("the engine: every change is in place");
    Ok(())
}
