//! Hair, combed before the upscaler by the look of the picture: `LARP_PC_COMBED=4` (live; 1 to 3 are [`combed`](super::combed)'s).
//!
//! Which way a strand runs is that in which the picture changes least around it (`shaders/guessed.hlsl`): wrong more often than what the engine says, but hair
//! is mixed with hair only, never with what is behind it, and where no way is clear it stays as it is. Of all tried it was the one that looked best on hair
//! that swings (31 December). It is the program of that day, unchanged.
//!
//! It is made on a thread of its own when it is first asked for; until then, and when anything is missing, the upscaler gets what the engine gave.
use std::sync::{Arc, OnceLock};

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;

use super::combed::{self, FRAMES, GUESSED, Made, PICTURES, like};
use super::fidelityfx::{Dispatch, TEXTURES};
use super::intel_upscaler::turn;

const CODE: &[u8] = include_bytes!("../../shaders/guessed.dxil");
/// The picture, the marks, the motion, what is written.
const VIEWS: u32 = 4;

/// For the pictures of one upscaler.
#[derive(Default)]
pub(super) struct Guessed {
    made: Option<Arc<OnceLock<Result<Made, String>>>>,
    turn: u32,
    said: bool,
}

impl Guessed {
    /// Records it, if it is wanted and there, and gives the picture for the upscaler. The list has other heaps and another program then.
    ///
    /// # Safety
    /// The list is open; its textures are at home, are there again afterwards, and live until the card is through with it, as this does.
    pub(super) unsafe fn before(
        &mut self,
        device: &ID3D12Device,
        engines: &Dispatch,
        list: &ID3D12GraphicsCommandList7,
        textures: &[Option<ID3D12Resource>; TEXTURES],
    ) -> Option<ID3D12Resource> {
        if combed::wanted() != GUESSED {
            return None;
        }
        let [Some(colour), Some(depth), Some(motion), ..] = textures else { return None };
        let made = self.made.get_or_insert_with(|| {
            let (slot, size, device) = (Arc::new(OnceLock::new()), like(colour), device.clone());
            let to = slot.clone();
            let make = move || drop(to.set(Made::new(&device, CODE, VIEWS, size)));
            if std::thread::Builder::new().name("pc-guessed".into()).spawn(make).is_err() {
                let _ = slot.set(Err("no thread for it".into()));
            }
            slot
        });
        let made = match made.get()? {
            Ok(made) => made,
            Err(why) => {
                if !std::mem::replace(&mut self.said, true) {
                    tracing::warn!("PC renderer: hair is not combed before the upscaler: {why}");
                }
                return None;
            }
        };
        // The marks are the second plane of the depth.
        let marks = match DXGI_FORMAT(like(depth).2) {
            DXGI_FORMAT_R32G8X24_TYPELESS => DXGI_FORMAT_X32_TYPELESS_G8X24_UINT,
            DXGI_FORMAT_R24G8_TYPELESS => DXGI_FORMAT_X24_TYPELESS_G8_UINT,
            _ => return None,
        };
        let size = engines.render;
        let holds = |t: &ID3D12Resource| like(t).0 >= u64::from(size[0]) && like(t).1 >= size[1];
        if like(colour) != made.like || size.contains(&0) || ![colour, depth, motion].into_iter().all(holds) {
            return None;
        }
        self.turn = (self.turn + 1) % FRAMES;
        let (first, picture) = (self.turn * VIEWS, &made.pictures[self.turn as usize % PICTURES]);
        let second_plane = D3D12_SHADER_RESOURCE_VIEW_DESC {
            Format: marks,
            ViewDimension: D3D12_SRV_DIMENSION_TEXTURE2D,
            Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
            Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 { Texture2D: D3D12_TEX2D_SRV { MipLevels: 1, PlaneSlice: 1, ..Default::default() } },
        };
        // (0: always, not only as far as it moves.)
        let words = [first, size[0], size[1], 0, 1f32.to_bits(), 1f32.to_bits()];
        let read = D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE;
        let lent = [(colour, read), (depth, read), (motion, read), (picture, D3D12_RESOURCE_STATE_UNORDERED_ACCESS)];
        // SAFETY: the caller's; views of textures that are there, in places no list of the card's reads any more; our own root signature, with these numbers.
        unsafe {
            device.CreateShaderResourceView(colour, None, made.at(first));
            device.CreateShaderResourceView(depth, Some(&second_plane), made.at(first + 1));
            device.CreateShaderResourceView(motion, None, made.at(first + 2));
            device.CreateUnorderedAccessView(picture, None, None, made.at(first + 3));
            turn(list, &lent, false);
            list.SetDescriptorHeaps(&[Some(made.heap.clone())]);
            list.SetComputeRootSignature(&made.signature);
            list.SetPipelineState(&made.state);
            list.SetComputeRoot32BitConstants(0, words.len() as u32, words.as_ptr().cast(), 0);
            list.Dispatch(size[0].div_ceil(8), size[1].div_ceil(8), 1);
            turn(list, &lent, true);
        }
        if !std::mem::replace(&mut self.said, true) {
            tracing::warn!("PC renderer: hair is combed by the look of the picture before the upscaler, {}x{} (LARP_PC_COMBED=4)", size[0], size[1]);
        }
        Some(picture.clone())
    }
}

#[cfg(test)]
impl Guessed {
    /// Has it made, and waits.
    pub(super) fn now(&mut self, device: &ID3D12Device, of: &ID3D12Resource) {
        let slot = Arc::new(OnceLock::new());
        let made = Made::new(device, CODE, VIEWS, like(of));
        assert!(made.is_ok(), "{:?}", made.err());
        let _ = slot.set(made);
        self.made = Some(slot);
    }
}
