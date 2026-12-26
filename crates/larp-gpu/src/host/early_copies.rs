//! Texture uploads recorded as they land, not when a submission starts.
//!
//! A frame that meets a thousand new textures had their six thousand copies
//! recorded one after another on the submitting thread (`Host::mips_send`):
//! 2.7 us each, up to 25 ms of one frame (RX 6800, 12/26). Nothing about
//! them waits for the submission: a texture no drain has had is in the copy
//! state it was made in, and nothing reads it. So the thread that detiled
//! the bytes records the copies into one of a few open lists, and the drain
//! only closes those and sends them ahead of its own.
//!
//! The one thing to keep apart is the drain that moves a texture out of the
//! copy state. It marks every texture it is about to move
//! ([`Hosted::begin_drain`]) and then takes the open lists, each under its
//! lock; a recorder looks at the mark under the same lock. So copies into a
//! texture are either in a list this drain takes, ahead of the move, or are
//! left to the drain's own list.

use super::*;
use crate::mips::Op;
use crate::texevents::{Hosted, Maker};

/// Lists open at once: a thread takes one no other is recording into.
const LISTS: usize = 4;

pub(super) struct Open {
    pub small: Small,
    /// The textures and upload buffers its copies name, until it has run.
    pub holds: Vec<(std::sync::Arc<Hosted>, ID3D12Resource)>,
}

static OPEN: [std::sync::Mutex<Option<Open>>; LISTS] = [const { std::sync::Mutex::new(None) }; LISTS];

fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    crate::perf_flags::env_bool(&ON, "LARP_EARLY_COPIES", "texture uploads recorded as they land")
}

/// Records an upload's copies now if its texture had no drain yet; the drain
/// that takes the op, or an earlier one, sends them.
pub(crate) fn record(op: &mut Op) {
    let Op::Upload { into, buffer, copies, recorded } = op else { return };
    if copies.is_empty() || !on() {
        return;
    }
    let Some(host) = host() else { return };
    // Made here if it was not already, outside the lock.
    let Some(texture) = into.texture(Maker::Drain) else { return };
    let mut open = OPEN
        .iter()
        .find_map(|o| o.try_lock().ok())
        .unwrap_or_else(|| OPEN[0].lock().unwrap_or_else(|e| e.into_inner()));
    if into.draining() || into.ready() {
        return;
    }
    if open.is_none() {
        let Some(small) = host.small_list() else { return };
        *open = Some(Open { small, holds: Vec::new() });
    }
    let Some(open) = open.as_mut() else { return };
    for &(subresource, footprint) in copies.iter() {
        // SAFETY: an open list only this thread records into (the lock); a
        // live texture and buffer, held until the list has run; subresource
        // and footprint inside them; the texture is in the copy state.
        unsafe {
            let to = D3D12_TEXTURE_COPY_LOCATION {
                pResource: std::mem::transmute_copy(texture),
                Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
                Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: subresource },
            };
            let from = D3D12_TEXTURE_COPY_LOCATION {
                pResource: std::mem::transmute_copy(&*buffer),
                Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
                Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { PlacedFootprint: footprint },
            };
            open.small.1.CopyTextureRegion(&to, 0, 0, 0, &from, None);
        }
    }
    open.holds.push((into.clone(), buffer.clone()));
    *recorded = true;
}

/// The lists recorded so far, still open. After the marks (module comment).
pub(super) fn take() -> Vec<Open> {
    OPEN.iter().filter_map(|o| o.lock().unwrap_or_else(|e| e.into_inner()).take()).collect()
}
