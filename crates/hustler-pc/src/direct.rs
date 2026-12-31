//! Direct draws inside V7 (`LARP_DIRECT=1`): the engine's graphics functions call Direct3D 12 themselves, on the engine's threads, and none of the
//! console's command lists is written, read or translated. This is the one door between V7 and the renderer; without the switch nothing here runs
//! and V7's translator draws as before.
//!
//! The renderer is Hustler's (Macko/hustler-amd, GPL-3.0-or-later, itself a fork of VODKA). V7 brings the loader, the patches of the game's
//! code, the sound, input, saves and settings.
use std::path::PathBuf;

pub use crate::render::Places;
pub use crate::settings::{Textures, Told, Wishes};
pub use crate::system::{Game, Messages};

/// Takes the low addresses the renderer will want ([`crate::render::space::reserve_low`]): first of all in the process, if it draws directly.
pub fn reserve_low() {
    if wanted() {
        crate::render::space::reserve_low();
    }
}

/// How many commands the calling thread sent to the engine's async compute since the last call.
pub fn sent_async() -> u32 {
    crate::render::hooks::sent_async()
}

/// Whether the direct renderer draws in this run.
pub fn wanted() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("LARP_DIRECT").is_ok_and(|v| v.trim() == "1"))
}

/// What the performance panel shows of the renderer: pictures a second (if some are generated), how busy the card is, its memory (the game's, Windows'
/// limit), the upscaler's sizes, pipelines not made yet.
#[allow(clippy::type_complexity)]
pub fn figures() -> (Option<f32>, Option<f32>, Option<[u64; 2]>, Option<[u32; 4]>, u64) {
    use crate::render as r;
    (r::screen::rate(), r::card_busy(), r::card_memory_used(), r::upscaling(), r::pipelines_waiting())
}

/// Frame generation, for the menu: whether AMD's library and Intel's can make pictures here, and whether Intel's makes them now (none: nobody does).
pub fn generation() -> ([bool; 2], Option<bool>) {
    crate::render::between::makers()
}

/// And what it holds: pipelines that are made, the card's memory by what it is for, the bytes the processor has written into it since the start.
pub fn holds() -> (u64, Vec<(&'static str, u64)>, u64) {
    crate::render::holds()
}

/// Bytes in use and all there may be: of the engine's streamed memory, of the card's.
pub fn room_left() -> Option<[[u64; 2]; 2]> {
    Some([crate::system::in_use()?, crate::render::card_memory_used()?])
}

/// Where the finished programs are (`LARP_PC_RENDER_PACK`), and what is kept of pipelines.
pub fn places(pipelines: PathBuf) -> Result<Places, String> {
    let programs = std::env::var_os("LARP_PC_RENDER_PACK").map(PathBuf::from).ok_or("direct: LARP_PC_RENDER_PACK names no pack of programs")?;
    Ok(Places { programs, pipelines })
}

/// The device this process draws with, made before anybody asks for one.
pub fn card() -> Result<(), String> {
    crate::render::card()
}

/// More room for the engine's list of what to draw. Before anything else is changed in the program.
///
/// # Safety
/// The build of [`crate::title::BUILD`] is mapped at `base`, nothing of it runs yet and nothing in it is changed.
pub unsafe fn room(base: usize) {
    // SAFETY: by contract.
    unsafe { crate::engine::scene_queue::room(base) }
}

/// Whether this process only compiles pipelines (the game starts such a one before play when some are missing): does that then.
pub fn compiles(places: impl FnOnce() -> Result<Places, String>) -> Option<Result<(), String>> {
    let threads = crate::render::only_compiles()?;
    Some(crate::render::card().and_then(|()| crate::render::compile_everything(&places()?, threads)))
}

/// Puts all of it in place. Behind [`card`], V7's binding of the imports and its recording threads; before V7's other patches, which leave alone
/// what they do not find as they know it.
///
/// # Safety
/// The build of [`crate::title::BUILD`], described by `info`, is mapped at `base` for good, and nothing of it runs yet.
pub unsafe fn install(hash: &str, base: usize, info: &larp_pe::ImageInfo, places: &Places, told: Told, game: Game<'_>) -> Result<(), String> {
    if hash != crate::title::BUILD {
        return Err("direct: it is known for one build of the game, and this is another".into());
    }
    crate::settings::told(told);
    let _ = crate::render::FSR_VERSION.set(game.fsr_version);
    // SAFETY: by contract.
    unsafe {
        crate::scale::install(base)?;
        crate::engine::install(base)?;
        crate::render::install(base, places)?;
        crate::system::install(base, info, game)
    }
}

/// Whether what the player says of the game's textures counts while it runs. After [`install`].
pub fn textures_live() -> bool {
    crate::render::samplers_go_live()
}
