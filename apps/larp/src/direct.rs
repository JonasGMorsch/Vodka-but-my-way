//! V7's side of the direct renderer (`LARP_DIRECT=1`, `hustler_pc::direct`): what it hears of settings, folders, window and end.
use std::path::{Path, PathBuf};

use anyhow::{Error, Result};
use hustler_pc::direct::{self, Game, Textures, Told, Wishes};
use larp_game::settings::{SETTINGS, Target};
use larp_hle::settings::stands_at;

pub use hustler_pc::direct::wanted;

fn number(name: &str) -> Option<f64> {
    std::env::var(name).ok().and_then(|v| v.trim().parse().ok())
}

/// Where unpacked textures and pipelines are kept: `LARP_DIRECT_CACHE`, else a folder of its own in V7's cache.
fn kept(cache: PathBuf) -> PathBuf {
    std::env::var_os("LARP_DIRECT_CACHE").map_or(cache, PathBuf::from)
}

/// This process was started to compile pipelines and nothing else.
pub fn compiles() -> Option<Result<()>> {
    let places = || {
        let own = || larp_core::Config::load()?.cache_subdir("direct");
        direct::places(kept(own().map_err(|e| e.to_string())?).join("pipelines"))
    };
    direct::compiles(places).map(|done| done.map_err(Error::msg))
}

/// The settings file, the variables and the F10 menu, as the renderer takes them.
fn wishes() -> Wishes {
    // (No picture's: the title's code. It is looked at as often.)
    crate::hooks::aim_vignette_turns();
    static RATE: std::sync::OnceLock<Option<Target>> = std::sync::OnceLock::new();
    let rate = *RATE.get_or_init(|| SETTINGS.iter().find(|s| s.key == "frame_rate").map(|s| s.target));
    Wishes {
        drawn_part: stands_at(Target::UpscalerScale).map(|v| v as f32),
        sharpening: stands_at(Target::Sharpening).filter(|&v| v > 0.0).map(|v| v as f32),
        upscaled_by_intel: stands_at(Target::Upscaler) == Some(3.0),
        between: stands_at(Target::FrameGeneration).is_some_and(|v| v >= 1.0),
        by_intel: stands_at(Target::FrameGenerator) == Some(3.0),
        most: rate.and_then(stands_at).filter(|&v| v > 0.0).map(|v| v.round() as u32),
        evenly: larp_gpu::frame::frame_pacing(),
        whole_screen: stands_at(Target::DisplayMode) != Some(0.0),
        textures: Textures {
            // ("sharp", which is the default, "soft", "off".)
            bias_less: match stands_at(Target::TextureSharpness) {
                Some(1.0) => Some(1.0),
                Some(2.0) => None,
                _ => Some(0.0),
            },
            slanted: stands_at(Target::AnisotropicFiltering) != Some(0.0),
        },
    }
}

/// Frame generation for the F10 menu: this renderer changes between AMD's and Intel's, and turns both off, while the game runs.
fn generation() -> larp_gpu::dlssfg::Live {
    use larp_gpu::dlssfg::{Backend, Blocked, Cap, Live};
    let ([amds, intels], now) = direct::generation();
    let one = |there: bool| if there { Ok(Cap { most: 2, known: true }) } else { Err(Blocked::NotInstalled) };
    Live {
        generators: [Err(Blocked::Unsupported("The Radeon native renderer has FSR and XeSS frame generation.")), one(amds), one(intels)],
        auto: amds.then_some(Backend::Fsr),
        switch_xess: true,
        running: now.map(|intels| (if intels { Backend::Xess } else { Backend::Fsr }, 2)),
        upscaling: direct::figures().3.is_some(),
        ..Live::default()
    }
}

/// Card, engine, renderer, memory and files. After the recording threads, before every other patch of V7's.
pub fn install(hash: &str, image: &larp_loader::LoadedImage, folder: &Path, temporary: &Path, cache: PathBuf, stream_budget: Option<u64>, libraries: Vec<(usize, &larp_pe::ImageInfo)>) -> Result<()> {
    // (What V7 unpacked in earlier runs, 25 GB here: read in place, not written twice. `LARP_DIRECT_LENT=0`: not looked at.)
    let lent = cache.parent().map(|all| all.join("dstorage")).filter(|there| there.is_dir() && number("LARP_DIRECT_LENT") != Some(0.0));
    let cache = kept(cache);
    let [unpacked, pipelines] = ["dstorage", "pipelines"].map(|name| cache.join(name));
    for folder in [&unpacked, &pipelines] {
        std::fs::create_dir_all(folder)?;
    }
    let places = direct::places(pipelines).map_err(Error::msg)?;
    let told = Told {
        output: larp_hle::settings::output_size,
        wishes,
        frame: larp_gpu::frame::begun_by_direct,
    };
    let bytes = number("LARP_DIRECT_CACHE_GB").unwrap_or(8.0) * f64::from(1 << 30);
    let game = Game {
        libraries,
        folder: folder.to_owned(),
        temporary: temporary.to_owned(),
        unpacked: (bytes > 0.0).then_some((unpacked, bytes as u64)),
        lent,
        stream_budget,
        marks: larp_gpu::marks_known(),
        fsr_version: larp_gpu::fsr::version_picked,
        around_turn: |turn| crate::title_opt::small_cuts::frame_heaps_flip(turn),
        intel_computes: larp_gpu::xefg::lists_for_compute,
        anti_lag: hustler_pc::render::anti_lag::AntiLag { tick: larp_gpu::antilag::lent_tick, ends: larp_gpu::antilag::lent_ends, shows: larp_gpu::antilag::lent_shows },
        panels: larp_gpu::overlay::direct::over,
        messages: larp_gpu::window_input,
        leave: |code| {
            larp_hle::modules::lifecycle::end_for(if code == 0 { "the window was closed" } else { "the card is gone" });
            // (Its own thread ends the process once the saves are written.)
            if code != 0 {
                std::thread::sleep(std::time::Duration::from_secs(12));
            }
        },
    };
    larp_gpu::overlay::direct::figures_from(|| {
        let (shown, busy, memory, sizes, waiting) = direct::figures();
        larp_gpu::overlay::direct::Figures { shown, maker: if wishes().by_intel { "XeSS" } else { "FSR" }, busy, memory, sizes, waiting }
    });
    larp_gpu::overlay::direct::holds_from(direct::holds);
    larp_gpu::dlssfg::live_from(generation);
    larp_gpu::pager::room_from(direct::room_left);
    direct::card().map_err(Error::msg)?;
    // SAFETY: the image is of the build `hash` names, mapped for good, and none of its code runs yet.
    unsafe { direct::install(hash, image.base(), image.info(), &places, told, game) }.map_err(Error::msg)?;
    larp_hle::settings::radeon_native(direct::textures_live());
    Ok(())
}
