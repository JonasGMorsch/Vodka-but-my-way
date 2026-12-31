//! What the rest of V7 tells the direct renderer of the player's settings. (Its own file, menu and profiles stayed behind: V7 has those.)
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock, PoisonError};

use crate::render::live::Live;

/// So much memory of the card's may be in pictures the engine gave up before a change of the drawn size has it make others.
pub(crate) const GIVEN_UP: u64 = 512 << 20;

/// What the player wants of the picture. None: they say nothing of it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Wishes {
    /// The part of the output's width and height that is drawn.
    pub drawn_part: Option<f32>,
    pub sharpening: Option<f32>,
    /// Intel's upscaler, else AMD's (this renderer has no other).
    pub upscaled_by_intel: bool,
    /// Pictures between the engine's, and whether Intel's library is to make them (else AMD's).
    pub between: bool,
    pub by_intel: bool,
    /// The most frames a second.
    pub most: Option<u32>,
    /// Pictures in even steps where the engine cannot keep its rate.
    pub evenly: bool,
    pub whole_screen: bool,
    pub textures: Textures,
}

/// How the game's textures are read.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Textures {
    /// How much of its upscaler's bias they get: all of it less so many levels, or none ([`crate::render`], `samplers.rs`).
    pub bias_less: Option<f32>,
    /// Surfaces seen at a slant with 16 samples, else as the engine wants it.
    pub slanted: bool,
}

impl Default for Textures {
    fn default() -> Self {
        Self { bias_less: None, slanted: true }
    }
}

#[derive(Clone, Copy)]
pub struct Told {
    /// The size of the picture.
    pub output: fn() -> Option<(u32, u32)>,
    pub wishes: fn() -> Wishes,
    /// A frame begins; whether the world is drawn.
    pub frame: fn(bool),
}

static TOLD: OnceLock<Told> = OnceLock::new();
static LAST: Mutex<Option<Wishes>> = Mutex::new(None);

pub(crate) fn told(by: Told) {
    let _ = TOLD.set(by);
    look();
}

/// Passes on what the player changed.
fn look() {
    let Some(t) = TOLD.get() else { return };
    crate::render::frames::panel(crate::system::window::refresh());
    let mut now = (t.wishes)();
    // (For tests: a run without hands turns frame generation as the menu does. 0: off, 1: AMD's, 2: Intel's.)
    static GENERATES: Live = Live::new("LARP_PC_FRAME_GENERATION");
    if let Some(n) = GENERATES.get() {
        (now.between, now.by_intel) = (n != 0, n == 2);
    }
    let before = LAST.lock().unwrap_or_else(PoisonError::into_inner).replace(now);
    if before == Some(now) {
        return;
    }
    tracing::info!(?now, "direct: what the player wants of the picture");
    crate::render::frames::limit(now.most);
    crate::render::frames::evenly(now.evenly);
    crate::render::sharpen(now.sharpening);
    crate::render::upscales_by_intel(now.upscaled_by_intel);
    crate::render::between::by_intel(now.by_intel);
    crate::render::between::want(now.between);
    if before.is_none_or(|b| b.whole_screen != now.whole_screen) {
        crate::system::window::covers(now.whole_screen);
    }
    if before.is_some_and(|b| b.drawn_part != now.drawn_part) {
        crate::scale::ask(now.drawn_part);
    }
}

pub(crate) fn frame_begins(world: bool) {
    static FRAMES: AtomicU32 = AtomicU32::new(0);
    if let Some(t) = TOLD.get() {
        (t.frame)(world);
        // (V7's menu says nothing when something changes: twice a second is soon enough.)
        if FRAMES.fetch_add(1, Relaxed) % 16 == 0 {
            look();
        }
    }
}

pub(crate) fn output() -> Option<(u32, u32)> {
    TOLD.get().and_then(|t| (t.output)())
}

/// (Seen from before the first [`look`] too: the engine's size is set before it runs.)
pub(crate) fn drawn_part() -> Option<f32> {
    TOLD.get().and_then(|t| (t.wishes)().drawn_part)
}

/// (Seen from before the first [`look`] too: the first samplers are made then.)
pub(crate) fn textures() -> Textures {
    let seen = LAST.lock().unwrap_or_else(PoisonError::into_inner).map(|w| w.textures);
    seen.or_else(|| TOLD.get().map(|t| (t.wishes)().textures)).unwrap_or_default()
}

/// AMD's upscaler, always: Intel's stands beside it ([`crate::render`]'s `intel_upscaler`), and this renderer has no other of V7's.
pub(crate) fn amds_upscaler() -> Option<bool> {
    Some(true)
}
