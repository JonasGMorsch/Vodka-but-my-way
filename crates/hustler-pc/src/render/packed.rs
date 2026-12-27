//! Pairs of a mesh program and a pixel program that hand each other the same numbers in fewer values.
//!
//! What the corners of a triangle hand on lies in values of four numbers each. The title's programs leave many of them half empty, and hand on numbers the pixel program behind
//! them never looks at. For a triangle of about a pixel that decides what it costs: on an RX 6800 1.05 ns with 6 values, 1.36 with 8, 2.08 with 11 and 2.49 with 14
//! ([`super::triangles_cost`]), and the pass into the engine's targets has 2.4 million of them, with 8.9 values each where 6.0 would do (12/27/2026).
//!
//! `victory-cache/scripts/pack_values.py` writes such pairs into a file. They are known by the two programs they stand for, byte for byte, and what those are bound to stays as it
//! is: only where a pipeline gets its codes ([`super::pipelines`]) does anybody know of it. A pair that is not in the file is taken as it was.
//!
//! `LARP_PC_PACKED_FILE=<file>`; without it there is none of this.
use std::collections::HashMap;
use std::ops::Range;
use std::sync::OnceLock;

use super::pack::{Code, Map};
use std::sync::Arc;

/// The sum a container has of all the rest of it.
type Sum = [u8; 16];

pub(super) struct File {
    map: Arc<Map>,
    all: HashMap<(Sum, Sum), [Range<usize>; 2]>,
}

fn sum(code: &[u8]) -> Option<Sum> {
    code.get(4..20).and_then(|s| s.try_into().ok()).filter(|s: &Sum| s.iter().any(|&b| b != 0))
}

/// The one that was asked for.
pub(super) fn asked() -> Option<&'static File> {
    static ASKED: OnceLock<Option<File>> = OnceLock::new();
    ASKED
        .get_or_init(|| {
            let path = std::env::var("LARP_PC_PACKED_FILE").ok().filter(|p| !p.trim().is_empty())?;
            match File::open(path.trim().as_ref()) {
                Ok(f) => {
                    tracing::info!("PC renderer: {} pairs of programs hand on their numbers in fewer values ({path})", f.all.len());
                    Some(f)
                }
                Err(why) => {
                    tracing::warn!("PC renderer: every pair of programs hands on what it did: {path}: {why}");
                    None
                }
            }
        })
        .as_ref()
}

impl File {
    /// `PACKED1` and how many, at 16 a row of 64 bytes for each (the sums of the two it stands for, and where each of the two codes is and how long), then the codes.
    pub(super) fn open(path: &std::path::Path) -> Result<File, String> {
        let map = Arc::new(Map::of(path)?);
        let b = map.bytes();
        if b.get(..8) != Some(b"PACKED1\0") {
            return Err("no file of that kind".into());
        }
        let long = |at: usize| b.get(at..at + 8).map(|w| u64::from_le_bytes(w.try_into().expect("eight")) as usize);
        let row = |n: usize| {
            let at = 16 + 64 * n;
            let part = |k: usize| {
                let (from, len) = (long(at + 32 + 16 * k)?, long(at + 40 + 16 * k)?);
                b.get(from..from.checked_add(len)?).map(|_| from..from + len)
            };
            let sums = (b.get(at..at + 16)?.try_into().ok()?, b.get(at + 16..at + 32)?.try_into().ok()?);
            Some((sums, [part(0)?, part(1)?]))
        };
        let all = (0..long(8).unwrap_or(0)).map(row).collect::<Option<HashMap<_, _>>>().ok_or("it ends too early")?;
        Ok(File { map, all })
    }

    /// The two that stand for these.
    pub(super) fn get(&self, first: &[u8], pixel: &[u8]) -> Option<[Code; 2]> {
        let of = self.all.get(&(sum(first)?, sum(pixel)?))?;
        Some(of.each_ref().map(|r| Code::of(&self.map, r.start, r.len())))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pair_is_known_by_both_its_programs() {
        let path = std::env::temp_dir().join(format!("hustler-packed-{}", std::process::id()));
        let code = |n: u8| [&b"DXBC"[..], &[n; 16], &[9; 12]].concat();
        let mut b = b"PACKED1\0".to_vec();
        b.extend(1u64.to_le_bytes());
        b.extend([[1u8; 16], [2; 16]].concat());
        b.extend([80u64, 32, 112, 32].iter().flat_map(|w| w.to_le_bytes()));
        b.extend([code(5), code(6)].concat());
        std::fs::write(&path, &b).unwrap();
        let f = File::open(&path).unwrap();
        let [first, pixel] = f.get(&code(1), &code(2)).unwrap();
        assert!(first[..] == code(5)[..] && pixel[..] == code(6)[..]);
        assert!(f.get(&code(2), &code(1)).is_none() && f.get(&code(1), &code(3)).is_none() && f.get(&code(0), &code(0)).is_none() && f.get(&[], &[]).is_none());
        // One that was cut off is no file.
        drop((first, pixel, f));
        std::fs::write(&path, &b[..b.len() - 1]).unwrap();
        assert!(File::open(&path).is_err());
        let _ = std::fs::remove_file(&path);
    }

    /// Pairs before and after `pack_values.py` draw the same picture, to the last bit, in all six targets (`pack_try.py` makes them: values of all widths and kinds, some
    /// of them read in part or not at all). `HUSTLER_PACKED_TRY`: their folder.
    #[test]
    #[ignore = "needs the pairs of pack_try.py"]
    fn packed_pairs_draw_what_they_drew() {
        use crate::render::draws_cost::signature;
        use crate::render::pipelines::Stream;
        use crate::render::testgpu::{Gpu, committed};
        use windows::Win32::Graphics::Direct3D12::*;
        use windows::Win32::Graphics::Dxgi::Common::*;
        use windows::core::Interface;
        const SIDE: u32 = 128;
        const ROW: u64 = 16 * SIDE as u64;
        let folder = std::path::PathBuf::from(std::env::var("HUSTLER_PACKED_TRY").unwrap());
        let Some(gpu) = Gpu::get() else { return };
        let d = &gpu.device;
        let device: ID3D12Device2 = d.cast().unwrap();
        let root = signature(d);
        // SAFETY: plain creations and lists of our own, run to their end.
        unsafe {
            let heap = d.CreateDescriptorHeap::<ID3D12DescriptorHeap>(&D3D12_DESCRIPTOR_HEAP_DESC { Type: D3D12_DESCRIPTOR_HEAP_TYPE_RTV, NumDescriptors: 6, ..Default::default() }).unwrap();
            let step = d.GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_RTV) as usize;
            let first = heap.GetCPUDescriptorHandleForHeapStart();
            let views: Vec<_> = (0..6).map(|i| D3D12_CPU_DESCRIPTOR_HANDLE { ptr: first.ptr + i * step }).collect();
            let targets: Vec<ID3D12Resource> = views
                .iter()
                .map(|v| {
                    let desc = D3D12_RESOURCE_DESC {
                        Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
                        Width: SIDE.into(),
                        Height: SIDE,
                        DepthOrArraySize: 1,
                        MipLevels: 1,
                        Format: DXGI_FORMAT_R32G32B32A32_FLOAT,
                        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                        Flags: D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET,
                        ..Default::default()
                    };
                    let own = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() };
                    let mut r: Option<ID3D12Resource> = None;
                    d.CreateCommittedResource(&own, D3D12_HEAP_FLAG_NONE, &desc, D3D12_RESOURCE_STATE_RENDER_TARGET, None, &mut r).unwrap();
                    let r = r.unwrap();
                    d.CreateRenderTargetView(&r, None, *v);
                    r
                })
                .collect();
            let back = committed(d, D3D12_HEAP_TYPE_READBACK, 6 * ROW * u64::from(SIDE), D3D12_RESOURCE_FLAG_NONE);
            let draw = |ms: &[u8], ps: &[u8]| -> Vec<u32> {
                let code = |b: &[u8]| D3D12_SHADER_BYTECODE { pShaderBytecode: b.as_ptr().cast(), BytecodeLength: b.len() };
                let mut s = Stream::default();
                s.add(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_ROOT_SIGNATURE, root.as_raw());
                s.add(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_MS, code(ms));
                s.add(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_PRIMITIVE_TOPOLOGY, D3D12_PRIMITIVE_TOPOLOGY_TYPE_TRIANGLE);
                s.add(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_PS, code(ps));
                let raster = D3D12_RASTERIZER_DESC { FillMode: D3D12_FILL_MODE_SOLID, CullMode: D3D12_CULL_MODE_NONE, DepthClipEnable: true.into(), ..Default::default() };
                s.add(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_RASTERIZER, raster);
                s.add(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_DEPTH_STENCIL1, D3D12_DEPTH_STENCIL_DESC1 { DepthEnable: false.into(), ..Default::default() });
                let mut formats = D3D12_RT_FORMAT_ARRAY { NumRenderTargets: 6, ..Default::default() };
                formats.RTFormats[..6].fill(DXGI_FORMAT_R32G32B32A32_FLOAT);
                s.add(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_RENDER_TARGET_FORMATS, formats);
                s.add(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_SAMPLE_DESC, DXGI_SAMPLE_DESC { Count: 1, Quality: 0 });
                let desc = D3D12_PIPELINE_STATE_STREAM_DESC { SizeInBytes: size_of_val(&s.0[..]), pPipelineStateSubobjectStream: s.0.as_mut_ptr().cast() };
                let pipeline: ID3D12PipelineState = device.CreatePipelineState(&desc).unwrap();
                gpu.run(|l| {
                    views.iter().for_each(|v| l.ClearRenderTargetView(*v, &[-7.0; 4], None));
                    l.OMSetRenderTargets(6, Some(views.as_ptr()), false, None);
                    l.RSSetViewports(&[D3D12_VIEWPORT { Width: SIDE as f32, Height: SIDE as f32, MaxDepth: 1.0, ..Default::default() }]);
                    l.RSSetScissorRects(&[windows::Win32::Foundation::RECT { left: 0, top: 0, right: SIDE as i32, bottom: SIDE as i32 }]);
                    l.SetGraphicsRootSignature(&root);
                    l.SetPipelineState(&pipeline);
                    l.DispatchMesh(256, 1, 1);
                    let turn = |to_copy: bool| {
                        let states = [D3D12_RESOURCE_STATE_RENDER_TARGET, D3D12_RESOURCE_STATE_COPY_SOURCE];
                        for t in &targets {
                            let mut b = D3D12_RESOURCE_BARRIER { Type: D3D12_RESOURCE_BARRIER_TYPE_TRANSITION, ..Default::default() };
                            b.Anonymous.Transition = std::mem::ManuallyDrop::new(D3D12_RESOURCE_TRANSITION_BARRIER {
                                pResource: std::mem::transmute_copy(t),
                                Subresource: D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES,
                                StateBefore: states[usize::from(!to_copy)],
                                StateAfter: states[usize::from(to_copy)],
                            });
                            l.ResourceBarrier(&[b]);
                        }
                    };
                    turn(true);
                    for (n, t) in targets.iter().enumerate() {
                        let mut to = D3D12_TEXTURE_COPY_LOCATION { pResource: std::mem::transmute_copy(&back), Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT, ..Default::default() };
                        to.Anonymous.PlacedFootprint = D3D12_PLACED_SUBRESOURCE_FOOTPRINT {
                            Offset: n as u64 * ROW * u64::from(SIDE),
                            Footprint: D3D12_SUBRESOURCE_FOOTPRINT { Format: DXGI_FORMAT_R32G32B32A32_FLOAT, Width: SIDE, Height: SIDE, Depth: 1, RowPitch: ROW as u32 },
                        };
                        let from = D3D12_TEXTURE_COPY_LOCATION { pResource: std::mem::transmute_copy(t), Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX, ..Default::default() };
                        l.CopyTextureRegion(&to, 0, 0, 0, &from, None);
                    }
                    turn(false);
                });
                let mut p = std::ptr::null_mut();
                back.Map(0, None, Some(&mut p)).unwrap();
                let all = std::slice::from_raw_parts(p.cast::<u32>(), (6 * 4 * SIDE * SIDE) as usize).to_vec();
                back.Unmap(0, None);
                all
            };
            let (mut pairs, mut wrong) = (0, Vec::new());
            for n in 0..200 {
                let read = |what: &str| std::fs::read(folder.join(format!("{n}.{what}.dxil")));
                let (Ok(ms), Ok(ps), Ok(ms2), Ok(ps2)) = (read("was.ms"), read("was.ps"), read("is.ms"), read("is.ps")) else { continue };
                let (was, is) = (draw(&ms, &ps), draw(&ms2, &ps2));
                let drawn = was.iter().filter(|&&w| w != (-7.0f32).to_bits()).count();
                assert!(drawn > was.len() / 2, "pair {n} draws hardly anything: {drawn}");
                pairs += 1;
                let others = was.iter().zip(&is).filter(|(a, b)| a != b).count();
                if others != 0 {
                    wrong.push(format!("pair {n}: {others} of {} numbers", was.len()));
                }
            }
            println!("{pairs} pairs drawn both ways, {} differ", wrong.len());
            assert!(pairs > 0 && wrong.is_empty(), "{}", wrong.join("; "));
        }
        let said = gpu.complaints();
        assert!(said.is_empty(), "{}", said.join(" | "));
    }
}
