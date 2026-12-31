//! The movement of hair, calmed before the upscaler: `LARP_PC_HAIR_MOTION=1`, `2` or `3` (live): the mean of the hair within 2, 4 or 6 pixels; 0: not. Nothing: 2.
//!
//! The engine tells its upscaler for each pixel of hair how its own strand moves. That is right, but the next pixel shows another strand: in swinging hair half of
//! the neighbours differ by more than a pixel and a tenth by more than five, where skin and cloth differ by a hundredth. An upscaler that follows it fetches
//! the frames before from all over the hair. So AMD's, Intel's and the generated pictures are given a movement in which a lock moves as one
//! (`shaders/calmed.hlsl`). No colour is touched, and hair that is still stays as it is. The engine's own picture of the movement stays, too.
//!
//! What is hair is noted by [`combed`](super::combed).
use std::sync::{Arc, OnceLock};

use windows::Win32::Graphics::Direct3D12::*;

use super::combed::{FRAMES, Made, PICTURES, like};
use super::live::Live;
use super::screen::{Use, barrier};

const CODE: &[u8] = include_bytes!("../../shaders/calmed.dxil");
/// The movement, the strands' numbers, what is written.
const VIEWS: u32 = 3;
/// How far around a pixel, in pixels to every side.
const REACHES: [u32; 3] = [2, 4, 6];

static SET: Live = Live::new("LARP_PC_HAIR_MOTION");

/// How it is wanted now. (2 looked best of all that was tried on hair that swings, and costs 0.1 ms with a head up close: 12/31/2026, RX 6800.)
pub(super) fn wanted() -> u64 {
    SET.get().unwrap_or(2)
}

/// For the pictures of one upscaler.
#[derive(Default)]
pub(super) struct Calmed {
    made: Option<Arc<OnceLock<Result<Made, String>>>>,
    turn: u32,
    said: bool,
}

impl Calmed {
    /// Records it, if it is wanted and there, and gives the movement for the upscaler: at home. The list has other heaps and another program then.
    ///
    /// # Safety
    /// The list is open and of a queue that draws; both textures are at home and live until the card is through with it, as this does.
    pub(super) unsafe fn before(
        &mut self,
        device: &ID3D12Device,
        list: &ID3D12GraphicsCommandList7,
        movement: &ID3D12Resource,
        strands: &ID3D12Resource,
    ) -> Option<ID3D12Resource> {
        let how = wanted();
        if how == 0 {
            return None;
        }
        let reach = REACHES[(how as usize - 1).min(REACHES.len() - 1)];
        let made = self.made.get_or_insert_with(|| {
            let (slot, size, device) = (Arc::new(OnceLock::new()), like(movement), device.clone());
            let to = slot.clone();
            let make = move || drop(to.set(Made::new(&device, CODE, VIEWS, size)));
            if std::thread::Builder::new().name("pc-calmed".into()).spawn(make).is_err() {
                let _ = slot.set(Err("no thread for it".into()));
            }
            slot
        });
        let made = match made.get()? {
            Ok(made) => made,
            Err(why) => {
                if !std::mem::replace(&mut self.said, true) {
                    tracing::warn!("PC renderer: the movement of hair is not calmed: {why}");
                }
                return None;
            }
        };
        // (Movement as large as the output has other pixels than the strands.)
        let (width, height, _) = made.like;
        if like(movement) != made.like || (like(strands).0, like(strands).1) != (width, height) {
            return None;
        }
        self.turn = (self.turn + 1) % FRAMES;
        let (first, picture) = (self.turn * VIEWS, &made.pictures[self.turn as usize % PICTURES]);
        let words = [first, width as u32, height, reach];
        // SAFETY: the caller's; views of textures that are there, in places no list of the card's reads any more; our own root signature, with these numbers.
        unsafe {
            device.CreateShaderResourceView(movement, None, made.at(first));
            device.CreateShaderResourceView(strands, None, made.at(first + 1));
            device.CreateUnorderedAccessView(picture, None, None, made.at(first + 2));
            barrier(list, picture, Use::Home, Use::Written);
            list.SetDescriptorHeaps(&[Some(made.heap.clone())]);
            list.SetComputeRootSignature(&made.signature);
            list.SetPipelineState(&made.state);
            list.SetComputeRoot32BitConstants(0, words.len() as u32, words.as_ptr().cast(), 0);
            list.Dispatch((width as u32).div_ceil(8), height.div_ceil(8), 1);
            barrier(list, picture, Use::Written, Use::Home);
        }
        if !std::mem::replace(&mut self.said, true) {
            tracing::warn!("PC renderer: the movement of hair is calmed before the upscaler, {width}x{height} (LARP_PC_HAIR_MOTION)");
        }
        Some(picture.clone())
    }
}

#[cfg(test)]
impl Calmed {
    /// Has it made, and waits.
    pub(super) fn now(&mut self, device: &ID3D12Device, of: &ID3D12Resource) {
        let slot = Arc::new(OnceLock::new());
        let made = Made::new(device, CODE, VIEWS, like(of));
        assert!(made.is_ok(), "{:?}", made.err());
        let _ = slot.set(made);
        self.made = Some(slot);
    }

    /// Turns it on or off for a test, which has it for itself as long as it keeps what this gives.
    pub(super) fn want(how: u64) -> std::sync::MutexGuard<'static, ()> {
        static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let alone = super::submit::lock(&ONE);
        SET.set(how);
        alone
    }
}
