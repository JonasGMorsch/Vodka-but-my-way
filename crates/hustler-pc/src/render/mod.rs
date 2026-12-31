//! The renderer: what draws the game's frame (`docs/PC_RENDER.md`).
//!
//! The engine's own graphics functions are replaced as a whole: what they would have written as console commands is read from the
//! engine's state and recorded into D3D12 command lists of ours. No console command, table or descriptor is made or read on the way.
//!
//! * [`desc`]: a pipeline as the engine describes it (programs by hash, fixed-function state).
//! * [`plan`]: what a pipeline of ours wants set before a draw or dispatch, in root parameter order.
//! * [`pack`]: the finished PC programs and their binding data ([`bindings`]). [`rootsig`]: a pipeline's root signature and its plan, made
//!   of that data. [`pipelines`]: all of it for a description, and the pipeline state from a thread of its own ([`values`] and [`joined`]: which
//!   programs fit each other; [`formats`]: the engine's formats as the card has them). [`programs`]: the engine's pipeline objects.
//! * [`card`]: which card, and its device. [`space`]: the title's memory on the card, [`buffers`]: what the engine puts into it. [`textures`], [`targets`], [`views`]: what is
//!   drawn into and read from. [`files`]: the textures of the game's files. [`rays`]: the structures rays are traced through.
//! * [`device`]: what the engine takes for the console's device; [`objects`], [`resources`], [`samplers`]: what that gives it; [`sizes`], [`pace`],
//!   [`met`]: what it answers and hears.
//! * [`engine`]: what is read of the engine's state. [`recorder`]: draws, dispatches, clears, copies and queries, made of it; [`layouts`]: the
//!   barriers between them. [`submit`]: the lists on the card's queues. [`present`]: the end of a frame. [`screen`]: the window.
//! * [`own`]: the programs of the pack one maker's cards are lost to, made anew ([`translated`]) out of the game's.
//! * [`hooks`]: the engine's functions that all this takes the place of, [`on256`]: numbers changed in others; [`start`]: how it gets there. [`sheet`]: what is in our textures,
//!   [`listing`]: what was drawn, [`crash`]: what the card was at when it stopped, [`driver`]: what the driver does about pipelines.
mod asleep;
mod ahead;
pub(crate) mod between;
mod xess;
pub mod bindings;
pub(crate) mod amds_sensors;
mod buffers;
mod cached;
mod card;
pub(crate) mod clock;
pub(crate) mod compiled;
mod calmed;
mod combed;
mod guessed;
mod crash;
mod driver;
mod driver_profile;
pub(crate) mod created;
pub mod desc;
mod device;
pub mod formats;
pub mod joined;
pub mod pack;
pub mod pipelines;
pub mod plan;
pub(crate) mod pool;
pub mod rootsig;
pub mod rows;
pub mod values;
pub(crate) mod decode;
mod ends;
mod fidelityfx;
mod fidelityfx_faster;
mod intel_upscaler;
pub(crate) mod engine;
mod fast;
mod field;
mod finished;
mod given_back;
pub(crate) mod files;
mod forms;
mod files_card;
mod files_tiles;
pub mod frames;
pub(crate) mod handles;
mod census;
mod helpers;
pub(crate) mod hooks;
pub(crate) mod kept;
pub(crate) mod labels;
pub(crate) mod late;
pub(crate) mod steps;
pub mod anti_lag;
mod layouts;
pub mod live;
pub(crate) mod libraries;
pub(crate) mod mapper;
mod met;
mod numbers;
mod objects;
mod on256;
mod own;
mod pace;
// The older renderer's, so that both show their pictures alike.
#[path = "../../../larp-gpu/src/frame/framepace.rs"]
#[allow(dead_code)]
mod framepace;
mod twins;
mod parts;
pub mod pictures;
mod present;
mod listing;
pub(crate) mod screen;
mod sheet;
pub(crate) mod places;
mod prepare;
pub(crate) mod programs;
pub(crate) mod rays;
pub(crate) mod read_back;
pub(crate) mod recorder;
mod rectangles;
pub(crate) mod records;
pub(crate) mod resources;
mod order;
mod sampler_places;
mod samplers;
mod sizes;
mod sorted;
mod showing;
pub(crate) mod slow;
pub(crate) mod space;
mod start;
mod stock;
pub(crate) mod submit;
pub(crate) mod targets;
pub(crate) mod textures;
mod textures_ahead;
pub(crate) mod by_card;
mod tokens;
pub mod translated;
mod trial;
mod packed;
mod runs;
mod turns;
pub(crate) mod views;
mod waits;
#[cfg(test)]
pub(crate) mod testgpu;
#[cfg(test)]
mod barriers_cost;
#[cfg(test)]
mod draws_cost;
#[cfg(test)]
mod dispatch_cost;
#[cfg(test)]
mod probe_rays_cost;
#[cfg(test)]
mod queues_side;
#[cfg(test)]
mod unmapped_side;
#[cfg(test)]
mod triangles_cost;
#[cfg(test)]
mod same;
#[cfg(test)]
mod spilled;

pub(crate) use files::Landing;
pub use prepare::{compile_everything, only_compiles};
pub use start::{Places, install};

/// Makes the device this renderer draws with. An error says what the PC's cards lack. Call once, before anything else asks for a device.
pub fn card() -> Result<(), String> {
    card::make().map_err(|e| format!("PC renderer: {e}"))
}

/// Wants pictures of everything this renderer draws into, at the end of the next frame: files whose names begin with `path`.
pub fn contact_sheet(path: &std::path::Path) {
    sheet::ask(path);
}

/// The function that stands for one of the console's library for its upscaler, if there is FSR.
/// Marks of memory ([`cached::Marks`], [`crate::system::Game::marks`]).
pub(crate) static MARKS: std::sync::OnceLock<cached::Marks> = std::sync::OnceLock::new();
/// Which of AMD's upscalers is made. (Set before [`install`]: that makes the first.)
pub(crate) static FSR_VERSION: std::sync::OnceLock<fn(&[String], bool) -> Option<usize>> = std::sync::OnceLock::new();
/// [`crate::system::Game::around_turn`].
pub(crate) static AROUND_TURN: std::sync::OnceLock<fn(&mut dyn FnMut())> = std::sync::OnceLock::new();
/// The game's samplers change with the player's settings, where the title makes its pictures anew: nothing is on the way to the card there.
/// Whether they can ([`crate::scale::at_remaking`]).
pub(crate) fn samplers_go_live() -> bool {
    crate::scale::at_remaking(crate::scale::Remade { waits: hooks::samplers_wait, change: hooks::samplers_anew })
}

/// Who makes Intel's frame generation work on a compute queue ([`crate::system::Game::intel_computes`]).
pub(crate) static INTEL_COMPUTES: std::sync::OnceLock<fn(&windows::Win32::Graphics::Direct3D12::ID3D12Device) -> bool> = std::sync::OnceLock::new();

pub(crate) fn upscaler(name: &str) -> Option<usize> {
    hooks::upscaler::import(name)
}

/// Which upscaler the engine gets for the one it picks.
pub(crate) fn upscaler_picked(own: u32) -> u32 {
    hooks::upscaler::picked(own)
}

/// The sizes of the last picture AMD's upscaler made: what was drawn, what it became (width and height, twice).
pub(crate) fn upscaling() -> Option<[u32; 4]> {
    hooks::upscaler::sizes()
}

/// Whether Intel's upscaler makes the pictures from now on, else AMD's.
pub(crate) fn upscales_by_intel(intels: bool) {
    intel_upscaler::want(intels);
}

/// How much AMD's upscaler sharpens from now on, 0 to 1; none: not at all.
pub(crate) fn sharpen(by: Option<f32>) {
    hooks::upscaler::sharpen(by.unwrap_or(0.0));
}

/// What the card did since the last call, by kinds of work, if its clock runs (`LARP_PC_RENDER_TIMES`).
pub(crate) fn card_times() -> Option<String> {
    clock::running().map(clock::Clock::line)
}

/// How many of the engine's pipelines are asked for and not made yet.
pub fn pipelines_waiting() -> u64 {
    hooks::pipelines_waiting()
}

/// Pipelines that are made, the card's memory by what it is for (a name and bytes), and the bytes the processor has written into it since the start.
pub(crate) fn holds() -> (u64, Vec<(&'static str, u64)>, u64) {
    hooks::holds()
}

/// How many bytes of the card's memory are in pictures that the engine gave up and that are not gone yet.
pub(crate) fn pictures_given_up() -> u64 {
    hooks::pictures_given_up()
}

/// How many bytes of memory the card has (0: there is no card yet).
pub(crate) fn card_memory() -> u64 {
    card::get().map_or(0, |card| card.memory)
}

/// What the game has of the card's memory, and what Windows gives it.
pub(crate) fn card_memory_used() -> Option<[u64; 2]> {
    card::memory_used()
}

/// How busy the card is, in percent, if its driver says so.
pub(crate) fn card_busy() -> Option<f32> {
    driver_profile::busy().or_else(amds_sensors::busy)
}

/// Where so many bytes of the game's files go that somebody wants at this address.
pub(crate) fn landing(at: usize, bytes: usize) -> Landing {
    handles::files().map_or(Landing::There, |files| files.landing(at, bytes))
}

/// They are there, or (`ok`) will not come.
pub(crate) fn landed(landing: Landing, bytes: usize, ok: bool) {
    if let (Landing::Texture(buffer, from), Some(files)) = (landing, handles::files()) {
        files.bytes_landed(&buffer, from, bytes, ok);
    }
}

/// Streamed memory goes back to its pool, and others get it: nothing of it may be seen any more.
pub(crate) fn memory_goes(address: usize, bytes: usize) {
    hooks::streamed_out(address, bytes);
}

/// `LARP_PC_BACK_STREAMED=1`: the engine has taken a region of its streamed memory, before it reads the file into it. Put card memory
/// behind it then: no tile mappings are waited for while a street is drawn.
fn back_streamed() -> bool {
    static ON: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| std::env::var("LARP_PC_BACK_STREAMED").is_ok_and(|v| v.trim() == "1"));
    *ON
}

/// `LARP_PC_BACK_STREAMED_PIN=1`: that memory stays for good, even after the buffers in it leave (the next buffer at the same address finds
/// it there and never waits for a mapping again). Without it, a buffer that leaves hands its tiles back some frames later as usual.
fn back_streamed_pin() -> bool {
    static ON: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| std::env::var("LARP_PC_BACK_STREAMED_PIN").is_ok_and(|v| v.trim() == "1"));
    *ON
}

/// Heaps are to lie behind the pool of streamed memory from `from` until past `to`, but not past `end`, before anybody takes it. How far that is
/// asked for now (`from`: nobody is there yet).
pub(crate) fn memory_ahead(from: usize, to: usize, end: usize) -> usize {
    hooks::streamed_ahead(from, to, end)
}

/// The processor's own things have been put where that was asked for.
pub(crate) fn memory_not_ahead(address: usize, bytes: usize) {
    hooks::streamed_not_ahead(address, bytes);
}

/// Streamed memory has been handed out, at `address` for `bytes` bytes.
pub(crate) fn memory_comes(address: usize, bytes: usize) {
    if back_streamed() {
        hooks::streamed_in(address, bytes, back_streamed_pin());
    }
}
