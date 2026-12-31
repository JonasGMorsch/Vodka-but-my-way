//! Hair, combed before the upscaler: `LARP_PC_COMBED=1` (live), 2: only as far as it moves, 0 or nothing: not.
//!
//! The engine draws strands that are thinner than a pixel by dice, anew with every frame, and leaves it to its console's upscaler to make soft hair of that. AMD's
//! and Intel's do so while hair is still; when it swings they have little of the frames before, and the dice show as grain. So the picture they are given has
//! each pixel of hair blended with its neighbours along the strand (`shaders/combed.hlsl`). The engine's own picture stays as it is.
//!
//! It is made on a thread of its own when it is first asked for; until then, and when anything is missing, the upscaler gets what the engine gave.
use std::sync::{Arc, OnceLock};

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;

use super::fidelityfx::{Dispatch, TEXTURES};
use super::intel_upscaler::turn;
use super::live::Live;

const CODE: &[u8] = include_bytes!("../../shaders/combed.dxil");
/// The views of so many frames, one behind the other: the card is through with the first before it is its turn again.
const FRAMES: u32 = 8;
const VIEWS: u32 = 4;

static SET: Live = Live::new("LARP_PC_COMBED");

/// How it is wanted now.
fn wanted() -> u64 {
    SET.get().unwrap_or(0)
}

struct Made {
    signature: ID3D12RootSignature,
    state: ID3D12PipelineState,
    heap: ID3D12DescriptorHeap,
    step: u32,
    picture: ID3D12Resource,
    like: (u64, u32, i32),
}

// SAFETY: D3D12 objects are free-threaded.
unsafe impl Send for Made {}
// SAFETY: as above.
unsafe impl Sync for Made {}

fn like(texture: &ID3D12Resource) -> (u64, u32, i32) {
    // SAFETY: a plain query.
    let desc = unsafe { texture.GetDesc() };
    (desc.Width, desc.Height, desc.Format.0)
}

impl Made {
    fn new(device: &ID3D12Device, like: (u64, u32, i32)) -> Result<Made, String> {
        let failed = |what: &'static str| move |e: windows::core::Error| format!("{what}: {e}");
        // SAFETY: plain creations; a program of ours, with its root signature in it.
        unsafe {
            let signature: ID3D12RootSignature = device.CreateRootSignature(0, CODE).map_err(failed("its root signature"))?;
            let mut desc = D3D12_COMPUTE_PIPELINE_STATE_DESC {
                pRootSignature: std::mem::ManuallyDrop::new(Some(signature.clone())),
                CS: D3D12_SHADER_BYTECODE { pShaderBytecode: CODE.as_ptr().cast(), BytecodeLength: CODE.len() },
                ..Default::default()
            };
            let state = device.CreateComputePipelineState::<ID3D12PipelineState>(&desc);
            std::mem::ManuallyDrop::drop(&mut desc.pRootSignature);
            let heap = D3D12_DESCRIPTOR_HEAP_DESC {
                Type: D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,
                NumDescriptors: FRAMES * VIEWS,
                Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                NodeMask: 0,
            };
            Ok(Made {
                signature,
                state: state.map_err(failed("its program"))?,
                heap: device.CreateDescriptorHeap(&heap).map_err(failed("its views"))?,
                step: device.GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV),
                picture: super::screen::texture_to_write(device, like)?,
                like,
            })
        }
    }
}

/// For the pictures of one upscaler.
#[derive(Default)]
pub(super) struct Combed {
    made: Option<Arc<OnceLock<Result<Made, String>>>>,
    turn: u32,
    said: bool,
}

impl Combed {
    /// Records it, if it is wanted and there, and gives the picture for the upscaler. The list has other heaps and another program then.
    ///
    /// # Safety
    /// The list is open; its textures are at home, are there again afterwards, and live until the card is through with it, as this does.
    pub(super) unsafe fn before(&mut self, device: &ID3D12Device, engines: &Dispatch, list: &ID3D12GraphicsCommandList7, textures: &[Option<ID3D12Resource>; TEXTURES]) -> Option<ID3D12Resource> {
        let how = wanted();
        if how == 0 {
            return None;
        }
        let [Some(colour), Some(depth), Some(motion), ..] = textures else { return None };
        let made = self.made.get_or_insert_with(|| {
            let (slot, size, device) = (Arc::new(OnceLock::new()), like(colour), device.clone());
            let to = slot.clone();
            let make = move || drop(to.set(Made::new(&device, size)));
            if std::thread::Builder::new().name("pc-combed".into()).spawn(make).is_err() {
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
        let first = self.turn * VIEWS;
        let view = |format, plane| D3D12_SHADER_RESOURCE_VIEW_DESC {
            Format: format,
            ViewDimension: D3D12_SRV_DIMENSION_TEXTURE2D,
            Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
            Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 { Texture2D: D3D12_TEX2D_SRV { MipLevels: 1, PlaneSlice: plane, ..Default::default() } },
        };
        let [x, y] = engines.motion_scale.map(|s| if s == 0.0 { 1.0 } else { s });
        let words = [first, size[0], size[1], u32::from(how == 2), x.to_bits(), y.to_bits()];
        let lent = [
            (colour, D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE),
            (depth, D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE),
            (motion, D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE),
            (&made.picture, D3D12_RESOURCE_STATE_UNORDERED_ACCESS),
        ];
        // SAFETY: the caller's; views of textures that are there, in places no list of the card's reads any more; our own root signature, with these numbers.
        unsafe {
            let start = made.heap.GetCPUDescriptorHandleForHeapStart();
            let at = |n: u32| D3D12_CPU_DESCRIPTOR_HANDLE { ptr: start.ptr + (first + n) as usize * made.step as usize };
            device.CreateShaderResourceView(colour, None, at(0));
            device.CreateShaderResourceView(depth, Some(&view(marks, 1)), at(1));
            device.CreateShaderResourceView(motion, None, at(2));
            device.CreateUnorderedAccessView(&made.picture, None, None, at(3));
            turn(list, &lent, false);
            list.SetDescriptorHeaps(&[Some(made.heap.clone())]);
            list.SetComputeRootSignature(&made.signature);
            list.SetPipelineState(&made.state);
            list.SetComputeRoot32BitConstants(0, words.len() as u32, words.as_ptr().cast(), 0);
            list.Dispatch(size[0].div_ceil(8), size[1].div_ceil(8), 1);
            turn(list, &lent, true);
        }
        if !std::mem::replace(&mut self.said, true) {
            tracing::info!("PC renderer: hair is combed before the upscaler, {}x{} (LARP_PC_COMBED)", size[0], size[1]);
        }
        Some(made.picture.clone())
    }
}

#[cfg(test)]
impl Combed {
    /// Has it made, and waits.
    pub(super) fn now(&mut self, device: &ID3D12Device, of: &ID3D12Resource) {
        let slot = Arc::new(OnceLock::new());
        let made = Made::new(device, like(of));
        assert!(made.is_ok(), "{:?}", made.err());
        let _ = slot.set(made);
        self.made = Some(slot);
    }

    pub(super) fn want(how: u64) {
        SET.set(how);
    }
}
