//! V7's side of the direct renderer (`LARP_DIRECT=1`, `hustler_pc::direct`): what it hears of settings, folders, window and end.
use std::path::{Path, PathBuf};

use anyhow::{Error, Result};
use hustler_pc::direct::{self, Game, Told};

pub use hustler_pc::direct::wanted;

fn number(name: &str) -> Option<f64> {
    std::env::var(name).ok().and_then(|v| v.trim().parse().ok())
}

/// Where unpacked textures and pipelines are kept: `LARP_DIRECT_CACHE`, else a folder of its own in V7's cache.
fn kept(cache: PathBuf) -> PathBuf {
    std::env::var_os("LARP_DIRECT_CACHE").map_or(cache, PathBuf::from)
}

/// Card, engine, renderer, memory and files. After the recording threads, before every other patch of V7's.
pub fn install(hash: &str, image: &larp_loader::LoadedImage, folder: &Path, temporary: &Path, cache: PathBuf, stream_budget: Option<u64>) -> Result<()> {
    let cache = kept(cache);
    let [unpacked, pipelines] = ["dstorage", "pipelines"].map(|name| cache.join(name));
    for folder in [&unpacked, &pipelines] {
        std::fs::create_dir_all(folder)?;
    }
    let places = direct::places(pipelines).map_err(Error::msg)?;
    let told = Told {
        output: larp_hle::settings::output_size,
        drawn_part: || number("LARP_UPSCALER_SCALE").map(|v| v as f32),
        amds_upscaler: || Some(true),
        sharpening: || None,
        frame: larp_gpu::frame::begun_by_direct,
    };
    let bytes = number("LARP_DIRECT_CACHE_GB").unwrap_or(8.0) * f64::from(1 << 30);
    let game = Game {
        folder: folder.to_owned(),
        temporary: temporary.to_owned(),
        unpacked: (bytes > 0.0).then_some((unpacked, bytes as u64)),
        stream_budget,
        messages: larp_gpu::window_input,
        leave: |code| {
            larp_hle::modules::lifecycle::end_for(if code == 0 { "the window was closed" } else { "the card is gone" });
            // (Its own thread ends the process once the saves are written.)
            if code != 0 {
                std::thread::sleep(std::time::Duration::from_secs(12));
            }
        },
    };
    direct::card().map_err(Error::msg)?;
    // SAFETY: the image is of the build `hash` names, mapped for good, and none of its code runs yet.
    unsafe { direct::install(hash, image.base(), image.info(), &places, told, game) }.map_err(Error::msg)
}
