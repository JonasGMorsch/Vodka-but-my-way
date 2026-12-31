//! AMD's Anti-Lag 2 for this renderer (F10 "AMD Anti-Lag 2", `anti_lag`): the driver holds the beginning of the game's tick until the card is about to be
//! through with what it has, so that the pad is read late ([`super::late`] does the same by what frames waited, on any card).
//!
//! The driver's interface is V7's (`larp-gpu/src/antilag.rs`), which the program hands over ([`AntiLag`]): it has the option, the menu's word on it and
//! the driver's refusals. Here are the places: before the tick, behind the last list of a frame, and at each present of the window.
//!
//! With generated pictures the driver has to be told which of the presents are of those, or it takes them for frames of the game. Intel's library presents
//! by itself, but through DXGI's table, where [`super::screen`]'s steps watch: there each is told of. Whether that makes the input younger beside XeSS is
//! not measured yet, so it rests while pictures are generated, as in V7, unless `LARP_PC_ANTI_LAG_FG=1` (can be turned while the game runs).
use std::sync::OnceLock;

use windows::Win32::Graphics::Direct3D12::ID3D12Device;

use super::between::{self, Maker};
use super::live::Live;

/// V7's calls to the driver. All return at once while the option is off.
pub struct AntiLag {
    /// Right before the game reads the pad, on its thread: the card, whether pictures are generated, and whether each present is told of then.
    pub tick: fn(&ID3D12Device, bool, bool),
    /// The last list of a frame is sent.
    pub ends: fn(),
    /// A present comes next: of a generated picture, or not.
    pub shows: fn(bool),
}

pub(crate) static BY: OnceLock<AntiLag> = OnceLock::new();
static BESIDE: Live = Live::new("LARP_PC_ANTI_LAG_FG");

fn beside() -> bool {
    BESIDE.get().is_some_and(|n| n != 0)
}

pub(super) fn tick() {
    if let (Some(by), Some(card)) = (BY.get(), super::card::get()) {
        let maker = between::maker();
        (by.tick)(&card.device, maker.is_some(), maker == Some(Maker::Intel) && beside());
    }
}

pub(super) fn ends() {
    if let Some(by) = BY.get() {
        (by.ends)();
    }
}

pub(super) fn shows(generated: bool) {
    if let Some(by) = BY.get() {
        (by.shows)(generated);
    }
}
