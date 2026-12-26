//! What the rest of V7 tells the direct renderer of the player's settings. (Its own file, menu and profiles stayed behind: V7 has those.)
use std::sync::OnceLock;

/// So much memory of the card's may be in pictures the engine gave up before a change of the drawn size has it make others.
pub(crate) const GIVEN_UP: u64 = 512 << 20;

/// Asked again whenever one of them is wanted, so that a change in V7's menu counts at once.
#[derive(Clone, Copy)]
pub struct Told {
    /// The size of the picture.
    pub output: fn() -> Option<(u32, u32)>,
    /// The part of its width and height that is drawn; none: as the engine has it.
    pub drawn_part: fn() -> Option<f32>,
    /// Whether AMD's upscaler is the player's; none: they say nothing of it.
    pub amds_upscaler: fn() -> Option<bool>,
    pub sharpening: fn() -> Option<f32>,
    /// A frame begins; whether the world is drawn.
    pub frame: fn(bool),
}

static TOLD: OnceLock<Told> = OnceLock::new();

pub(crate) fn told(by: Told) {
    let _ = TOLD.set(by);
}

pub(crate) fn frame_begins(world: bool) {
    if let Some(t) = TOLD.get() {
        (t.frame)(world);
    }
}

pub(crate) fn output() -> Option<(u32, u32)> {
    TOLD.get().and_then(|t| (t.output)())
}

pub(crate) fn drawn_part() -> Option<f32> {
    TOLD.get().and_then(|t| (t.drawn_part)())
}

pub(crate) fn amds_upscaler() -> Option<bool> {
    TOLD.get().and_then(|t| (t.amds_upscaler)())
}
