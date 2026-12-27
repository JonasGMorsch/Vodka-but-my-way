//! The pictures for Intel's frame generation made beside the engine's next frame.
//!
//! Its library wants the engine's picture twice: as the window gets it, with the interface and our panels over it, and without. Drawn on the engine's queue the two stood in
//! front of every frame, 0.54 ms on an RX 6800 at 3840x2160 (12/27, `pause_where.py`: "0.59 ms a frame, in 99.6% of them"). Here one dispatch writes both, on a queue for compute that
//! begins the moment the engine's list before is done.
//!
//! The engine's textures are only read, and lie as they lay. It has two of each at the least, as a display shows one while the other is drawn into; its queue waits for
//! the pictures of a frame at the end of the next, so none is written again before it was read. Whoever comes with the same texture twice in a row is drawn as before
//! ([`Layer::may`]).
//!
//! `LARP_FG_LAYER=1` (live; whether there is such a queue at all is said when the window gets its buffers).
use super::super::live::Live;
use super::*;

const BOTH: &[u8] = include_bytes!("../../shaders/screen_both.dxil");
const PANEL: &[u8] = include_bytes!("../../shaders/screen_panel.dxil");
/// Views for each list: the picture, the interface, the two that are written.
const VIEWS: u32 = 4;

static WANTED: Live = Live::new("LARP_FG_LAYER");

pub(super) fn wanted() -> bool {
    WANTED.get().is_some_and(|n| n != 0)
}

/// Whether there is to be such a queue: the switch is said at all, on or off.
pub(super) fn wanted_ever() -> bool {
    WANTED.get().is_some()
}

pub(super) struct Layer {
    queue: ID3D12CommandQueue,
    pub(super) air: Air,
    signature: ID3D12RootSignature,
    both: ID3D12PipelineState,
    panel: ID3D12PipelineState,
    views: ID3D12DescriptorHeap,
    /// The textures of the frame before.
    last: [usize; 2],
    /// How many frames were made here, and how many not though they were wanted here.
    pub(super) made: u64,
    pub(super) left: u64,
}

/// A picture of the engine's or none, and what lies over it.
pub(super) struct Wants<'a> {
    pub(super) under: (&'a Arc<Tex>, DXGI_FORMAT),
    pub(super) over: Option<(&'a Arc<Tex>, DXGI_FORMAT)>,
    pub(super) filtered: bool,
    /// Our panels and where the card finds them.
    pub(super) panes: &'a [(Arc<Pane>, u64)],
}

impl Layer {
    pub(super) fn new(device: &ID3D12Device) -> Result<Layer, String> {
        let kind = D3D12_COMMAND_LIST_TYPE_COMPUTE;
        let desc = D3D12_COMMAND_QUEUE_DESC { Type: kind, Priority: D3D12_COMMAND_QUEUE_PRIORITY_HIGH.0, ..Default::default() };
        // SAFETY: plain creations, with descriptions that live for the calls and programs of ours, which have their root signature in them.
        unsafe {
            let signature: ID3D12RootSignature = device.CreateRootSignature(0, BOTH).map_err(err("the root signature of the shown pictures"))?;
            let pipeline = |code: &[u8]| {
                let mut desc = D3D12_COMPUTE_PIPELINE_STATE_DESC {
                    pRootSignature: ManuallyDrop::new(Some(signature.clone())),
                    CS: D3D12_SHADER_BYTECODE { pShaderBytecode: code.as_ptr().cast(), BytecodeLength: code.len() },
                    ..Default::default()
                };
                let made = device.CreateComputePipelineState::<ID3D12PipelineState>(&desc);
                ManuallyDrop::drop(&mut desc.pRootSignature);
                made.map_err(err("a program for the shown pictures"))
            };
            let heap = D3D12_DESCRIPTOR_HEAP_DESC {
                Type: D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,
                NumDescriptors: VIEWS * IN_THE_AIR as u32,
                Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                ..Default::default()
            };
            Ok(Layer {
                queue: device.CreateCommandQueue(&desc).map_err(err("a queue for the shown pictures"))?,
                air: Air::new(device, kind)?,
                both: pipeline(BOTH)?,
                panel: pipeline(PANEL)?,
                views: device.CreateDescriptorHeap(&heap).map_err(err("views for the shown pictures"))?,
                signature,
                last: [0; 2],
                made: 0,
                left: 0,
            })
        }
    }

    /// Whether pictures of this format can be read and written by a program, as a panel over one needs.
    pub(super) fn writes(device: &ID3D12Device, format: DXGI_FORMAT) -> bool {
        let mut can = D3D12_FEATURE_DATA_FORMAT_SUPPORT { Format: format, ..Default::default() };
        // SAFETY: a question with room for its answer.
        let known = unsafe { device.CheckFeatureSupport(D3D12_FEATURE_FORMAT_SUPPORT, (&raw mut can).cast(), size_of_val(&can) as u32) };
        let all = D3D12_FORMAT_SUPPORT2_UAV_TYPED_LOAD | D3D12_FORMAT_SUPPORT2_UAV_TYPED_STORE;
        known.is_ok() && can.Support2 & all == all
    }

    /// Whether the frame with these textures can be made here: none of them was in the one before, so the engine draws the next into others.
    pub(super) fn may(&mut self, picture: &Arc<Tex>, over: Option<&Arc<Tex>>) -> bool {
        let now = [Arc::as_ptr(picture) as usize, over.map_or(0, |t| Arc::as_ptr(t) as usize)];
        let anew = now.iter().zip(&self.last).all(|(a, b)| *a == 0 || a != b);
        self.last = now;
        let may = wanted() && anew;
        self.made += u64::from(may);
        self.left += u64::from(wanted() && !anew);
        may
    }

    /// Makes a frame's two pictures (`wants`; none: they were drawn by the engine's queue) behind the last list of `engines`. [`Air::n`] of ours says then when they are there.
    pub(super) fn make(&mut self, device: &ID3D12Device, engines: &Air, set: &[Drawn; 2], size: [u32; 2], format: DXGI_FORMAT, wants: Option<&Wants<'_>>) -> Result<(), String> {
        let n = self.air.open(device)?;
        let flight = &mut self.air.all[n];
        let list = flight.list.clone();
        if let Some(w) = wants {
            flight.pictures.push(w.under.0.clone());
            flight.pictures.extend(w.over.map(|(t, _)| t.clone()));
            let first = VIEWS * n as u32;
            // SAFETY: an open list of ours; views that are this list's alone; textures that live until it has run (the set is the frame's until it is shown); programs with this
            // root signature.
            unsafe {
                let start = self.views.GetCPUDescriptorHandleForHeapStart().ptr;
                let step = device.GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV) as usize;
                let place = |i: u32| D3D12_CPU_DESCRIPTOR_HANDLE { ptr: start + step * (first + i) as usize };
                for (i, (tex, format)) in [Some(w.under), w.over].into_iter().enumerate().filter_map(|(i, p)| Some((i as u32, p?))) {
                    let desc = D3D12_SHADER_RESOURCE_VIEW_DESC {
                        Format: format,
                        ViewDimension: D3D12_SRV_DIMENSION_TEXTURE2D,
                        Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
                        Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 { Texture2D: D3D12_TEX2D_SRV { MipLevels: 1, ..Default::default() } },
                    };
                    device.CreateShaderResourceView(&tex.resource, Some(&desc), place(i));
                }
                for (i, drawn) in (2..).zip(set) {
                    let desc = D3D12_UNORDERED_ACCESS_VIEW_DESC { Format: format, ViewDimension: D3D12_UAV_DIMENSION_TEXTURE2D, ..Default::default() };
                    device.CreateUnorderedAccessView(&drawn.texture, None, Some(&desc), place(i));
                    barrier(&list, &drawn.texture, Use::Home, Use::Written);
                }
                list.SetDescriptorHeaps(&[Some(self.views.clone())]);
                list.SetComputeRootSignature(&self.signature);
                let what = u32::from(w.over.is_some()) | if w.filtered { 8 } else { 0 };
                let constants = [first, first + 1, what, 0, (size[0] as f32).to_bits(), (size[1] as f32).to_bits(), first + 2, first + 3];
                list.SetPipelineState(&self.both);
                list.SetComputeRoot32BitConstants(0, constants.len() as u32, constants.as_ptr().cast(), 0);
                list.Dispatch(size[0].div_ceil(8), size[1].div_ceil(8), 1);
                for (pane, sheet) in w.panes {
                    let ([x, y], [width, height]) = (pane.at, pane.size);
                    let constants = [x, y, width, height, 0, first + 3];
                    // (It reads what lies there.)
                    barrier(&list, &set[1].texture, Use::Written, Use::Written);
                    list.SetPipelineState(&self.panel);
                    list.SetComputeRoot32BitConstants(0, constants.len() as u32, constants.as_ptr().cast(), 0);
                    list.SetComputeRootShaderResourceView(1, *sheet);
                    list.Dispatch(width.div_ceil(8), height.div_ceil(8), 1);
                }
                set.iter().for_each(|drawn| barrier(&list, &drawn.texture, Use::Written, Use::Home));
            }
        }
        engines.before(&self.queue)?;
        self.air.fly(n, &self.queue)
    }

    pub(super) fn settle(&mut self) -> Result<(), String> {
        self.air.settle(&self.queue)
    }
}
