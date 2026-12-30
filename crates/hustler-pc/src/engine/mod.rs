//! What is changed in the engine itself, apart from the functions that reached for the console (those are [`crate::render`]'s, [`crate::system`]'s
//! and the sound's): mistakes of its own that a PC brings out, sizes it has for one screen only, and what the player's settings ask of it.
//!
//! All of it is of one build of the game. Every change compares the bytes it replaces first; one that does not fit stops the start, for then the
//! program is not the one these tables are of.
use std::sync::atomic::AtomicUsize;

use larp_game::hooks::{Function, Hooks};

pub(crate) mod bones;
pub(crate) mod jobs;
#[cfg(test)]
mod mapped;
mod camera;
mod late;
mod steps;
mod phase_room;
mod queue_put;
mod ranges;
mod records;
mod requests;
pub mod scene_queue;
mod shared_shader;
mod tables;
pub(crate) mod textures;
mod unheld;
mod uploads;
mod upscaler;
mod watchdog;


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

/// Puts in place what the direct renderer rests on: textures named by handles, and the engine's own slips that show with it (V7's versions of the
/// range and table fixes answer to its translator's books, so these stand in for them). The title cuts, the job loop and the like are V7's.
///
/// # Safety
/// The program of this build ([`crate::title::BUILD`]) is mapped at `base` and nothing of it runs yet.
pub unsafe fn install(base: usize) -> Result<(), String> {
    let hooks = places()?;
    // SAFETY: by contract.
    unsafe {
        ranges::install(base, hooks)?;
        requests::install(base)?;
        shared_shader::install(base)?;
        tables::install(base, hooks)?;
        textures::install(base)?;
        upscaler::install(base, hooks)?;
        for (what, done) in [
            ("records of draws", records::install(base)),
            ("a view's list", unheld::install(base, hooks)),
            ("the count of what is drawn", scene_queue::install(base)),
            ("the room for recording jobs", phase_room::install(base)),
            ("its watchdog", watchdog::install(base)),
            ("the beginning of its tick", late::install(base, hooks)),
            ("the time of its frame", steps::install(base, hooks)),
            ("the camera of its frame", camera::install(base, hooks)),
            ("a list of work that goes on after its end", uploads::install(base)),
        ] {
            if let Err(why) = done {
                tracing::warn!(why, "direct: {what} is left as it is");
            }
        }
    }
    Ok(())
}
