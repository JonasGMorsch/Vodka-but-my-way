//! Hair, combed before the upscaler: `LARP_PC_COMBED=1`, `2` or `3` (live): over 3, 6 or 10 pixels to either side; 0 or nothing: not.
//!
//! The engine draws strands that are thinner than a pixel by dice, anew with every frame, and leaves it to its console's upscaler to make soft hair of that. AMD's
//! and Intel's do so while hair is still; when it swings they have little of the frames before, and the dice show as grain. So the picture they are given has
//! hair blended along its strands (`shaders/combed.hlsl`). The engine's own picture stays as it is.
//!
//! Which way a strand runs is not guessed from the picture (that was wrong for half of the hair, and made thick wavy ropes of it): the programs that write
//! the surface of hair (`CS_ResolveToGBufferTiled_0` to `_7`) write that too, for the light. What they write into is noted as they are recorded ([`note`]). In a
//! frame without them there is nothing to do.
//!
//! It is made on a thread of its own when it is first asked for; until then, and when anything is missing, the upscaler gets what the engine gave.
use std::sync::{Arc, Mutex, OnceLock};

use windows::Win32::Graphics::Direct3D12::*;

use super::fidelityfx::Eye;
use super::live::Live;
use super::screen::{Use, barrier};
use super::submit::lock;
use super::textures::Tex;

const CODE: &[u8] = include_bytes!("../../shaders/combed.dxil");
/// The views of so many frames, one behind the other: the card is through with the first before it is its turn again.
pub(super) const FRAMES: u32 = 8;
const VIEWS: u32 = 5;
/// How far along a strand, in pixels to either side, and the Gauss there: shorter shows more of the dice, longer less of fine light and dark.
const LENGTHS: [(u32, f32); 3] = [(3, 1.5), (6, 3.0), (10, 5.0)];
/// Pictures by turns: the upscaler may still read the one of the frame before.
pub(super) const PICTURES: usize = 2;

/// The programs that write the surface of hair.
const WRITERS: [u64; 8] = [
    0x1c81_6562_6a58_1de4,
    0x0ccc_1487_7cbe_c21e,
    0xa83a_0864_ccef_9b67,
    0x7383_50c1_a01b_713a,
    0xd240_837d_597c_e9d1,
    0xf7fe_cc64_e2b9_8ed5,
    0x0c03_80d9_ec64_8626,
    0x54bc_c847_8432_ba15,
];
/// Where all of them have the strands' numbers, the normals and the directions: the table and the entries.
pub(super) const TABLE: u8 = 1;
pub(super) const ENTRIES: [u32; 3] = [3, 11, 10];

/// Those of the frame that is recorded.
static NOTED: Mutex<Option<[Arc<Tex>; 3]>> = Mutex::new(None);

/// Whether what this compute program works with is wanted.
pub(super) fn wants(program: u64) -> bool {
    WRITERS.contains(&program) && (!matches!(wanted(), 0 | GUESSED) || super::calmed::wanted() != 0)
}

pub(super) fn note(textures: [Arc<Tex>; 3]) {
    *lock(&NOTED) = Some(textures);
}

/// What was noted since the last time.
pub(super) fn noted() -> Option<[Arc<Tex>; 3]> {
    lock(&NOTED).take()
}

/// How the camera of a frame sees.
#[derive(Clone, Copy)]
pub(super) struct Sight {
    pub(super) eye: Eye,
    /// From the lowest to the highest it sees, radians, and the width by the height.
    pub(super) angle: f32,
    pub(super) aspect: f32,
}

/// This much of the switch asks for [`guessed`](super::guessed) instead.
pub(super) const GUESSED: u64 = 4;

static SET: Live = Live::new("LARP_PC_COMBED");

/// How it is wanted now.
pub(super) fn wanted() -> u64 {
    SET.get().unwrap_or(0)
}

/// A program of ours with its views, and the pictures it writes.
pub(super) struct Made {
    pub(super) signature: ID3D12RootSignature,
    pub(super) state: ID3D12PipelineState,
    pub(super) heap: ID3D12DescriptorHeap,
    step: u32,
    pub(super) pictures: [ID3D12Resource; PICTURES],
    pub(super) like: (u64, u32, i32),
}

// SAFETY: D3D12 objects are free-threaded.
unsafe impl Send for Made {}
// SAFETY: as above.
unsafe impl Sync for Made {}

pub(super) fn like(texture: &ID3D12Resource) -> (u64, u32, i32) {
    // SAFETY: a plain query.
    let desc = unsafe { texture.GetDesc() };
    (desc.Width, desc.Height, desc.Format.0)
}

impl Made {
    /// Where a view of its heap is written.
    pub(super) fn at(&self, view: u32) -> D3D12_CPU_DESCRIPTOR_HANDLE {
        // SAFETY: a plain query.
        let start = unsafe { self.heap.GetCPUDescriptorHandleForHeapStart() };
        D3D12_CPU_DESCRIPTOR_HANDLE { ptr: start.ptr + view as usize * self.step as usize }
    }

    pub(super) fn new(device: &ID3D12Device, code: &[u8], views: u32, like: (u64, u32, i32)) -> Result<Made, String> {
        let failed = |what: &'static str| move |e: windows::core::Error| format!("{what}: {e}");
        // SAFETY: plain creations; a program of ours, with its root signature in it.
        unsafe {
            let signature: ID3D12RootSignature = device.CreateRootSignature(0, code).map_err(failed("its root signature"))?;
            let mut desc = D3D12_COMPUTE_PIPELINE_STATE_DESC {
                pRootSignature: std::mem::ManuallyDrop::new(Some(signature.clone())),
                CS: D3D12_SHADER_BYTECODE { pShaderBytecode: code.as_ptr().cast(), BytecodeLength: code.len() },
                ..Default::default()
            };
            let state = device.CreateComputePipelineState::<ID3D12PipelineState>(&desc);
            std::mem::ManuallyDrop::drop(&mut desc.pRootSignature);
            let heap = D3D12_DESCRIPTOR_HEAP_DESC {
                Type: D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,
                NumDescriptors: FRAMES * views,
                Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                NodeMask: 0,
            };
            Ok(Made {
                signature,
                state: state.map_err(failed("its program"))?,
                heap: device.CreateDescriptorHeap(&heap).map_err(failed("its views"))?,
                step: device.GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV),
                pictures: [super::screen::texture_to_write(device, like)?, super::screen::texture_to_write(device, like)?],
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
    /// Records it, if it is wanted and there, and gives the picture for the upscaler: at home. The list has other heaps and another program then.
    ///
    /// # Safety
    /// The list is open and of a queue that draws; the textures are at home, of `render` or larger, and live until the card is through with it, as this does.
    pub(super) unsafe fn before(
        &mut self,
        device: &ID3D12Device,
        list: &ID3D12GraphicsCommandList7,
        colour: &ID3D12Resource,
        hair: [&ID3D12Resource; 3],
        render: [u32; 2],
        sight: Sight,
    ) -> Option<ID3D12Resource> {
        let how = wanted();
        if matches!(how, 0 | GUESSED) {
            return None;
        }
        let (reach, along) = LENGTHS[(how as usize - 1).min(LENGTHS.len() - 1)];
        let made = self.made.get_or_insert_with(|| {
            let (slot, size, device) = (Arc::new(OnceLock::new()), like(colour), device.clone());
            let to = slot.clone();
            let make = move || drop(to.set(Made::new(&device, CODE, VIEWS, size)));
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
        let holds = |t: &ID3D12Resource| like(t).0 >= u64::from(render[0]) && like(t).1 >= render[1];
        let opens = 1.0 / (sight.angle / 2.0).tan();
        if like(colour) != made.like || render.contains(&0) || !holds(colour) || !hair.into_iter().all(holds) || !opens.is_finite() || !(sight.aspect > 0.0) {
            return None;
        }
        self.turn = (self.turn + 1) % FRAMES;
        let (first, picture) = (self.turn * VIEWS, &made.pictures[self.turn as usize % PICTURES]);
        let axis = |[x, y, z]: [f32; 3]| [x.to_bits(), y.to_bits(), z.to_bits(), 0];
        let mut words = vec![first, render[0], render[1], reach, (opens / sight.aspect).to_bits(), opens.to_bits(), along.to_bits(), 0];
        words.extend([sight.eye.right, sight.eye.up, sight.eye.forward].into_iter().flat_map(axis));
        // SAFETY: the caller's; views of textures that are there, in places no list of the card's reads any more; our own root signature, with these numbers.
        unsafe {
            for (n, texture) in (0..).zip([colour].into_iter().chain(hair)) {
                device.CreateShaderResourceView(texture, None, made.at(first + n));
            }
            device.CreateUnorderedAccessView(picture, None, None, made.at(first + VIEWS - 1));
            barrier(list, picture, Use::Home, Use::Written);
            list.SetDescriptorHeaps(&[Some(made.heap.clone())]);
            list.SetComputeRootSignature(&made.signature);
            list.SetPipelineState(&made.state);
            list.SetComputeRoot32BitConstants(0, words.len() as u32, words.as_ptr().cast(), 0);
            list.Dispatch(render[0].div_ceil(8), render[1].div_ceil(8), 1);
            barrier(list, picture, Use::Written, Use::Home);
        }
        if !std::mem::replace(&mut self.said, true) {
            tracing::warn!("PC renderer: hair is combed along its strands before the upscaler, {}x{} (LARP_PC_COMBED)", render[0], render[1]);
        }
        Some(picture.clone())
    }
}

#[cfg(test)]
impl Combed {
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
        static ONE: Mutex<()> = Mutex::new(());
        let alone = lock(&ONE);
        SET.set(how);
        alone
    }
}
