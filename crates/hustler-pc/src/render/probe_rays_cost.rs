//! Two versions of the program that sends the rays of the screen's probes (f22a76fcb967ee59), over the same made-up scene: do they write the same, and which is
//! faster? (Not a test of anything: `HUSTLER_RAYS_A=<dxil> HUSTLER_RAYS_B=<dxil>`, run alone.) What it reads and the formats are as in a frame of the game.
use windows::Win32::Graphics::Direct3D::ID3DBlob;
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::core::Interface;

use super::testgpu::{Gpu, committed};

const PROBES: u32 = 2720;
const RAYS: u32 = 64;
/// (A group's count has five bits.)
const LANES: u32 = 31;
const UAV: D3D12_RESOURCE_FLAGS = D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS;

struct Dice(u64);
impl Dice {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 20) as u32
    }
    fn part(&mut self) -> f32 {
        (self.next() % 100_000) as f32 / 100_000.0
    }
    fn between(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.part()
    }
}

fn bytes(words: &[u32]) -> Vec<u8> {
    words.iter().flat_map(|w| w.to_le_bytes()).collect()
}

unsafe fn signature(d: &ID3D12Device) -> ID3D12RootSignature {
    let root = |kind, register, space| D3D12_ROOT_PARAMETER {
        ParameterType: kind,
        Anonymous: D3D12_ROOT_PARAMETER_0 { Descriptor: D3D12_ROOT_DESCRIPTOR { ShaderRegister: register, RegisterSpace: space } },
        ShaderVisibility: D3D12_SHADER_VISIBILITY_ALL,
    };
    let (srv, uav) = (D3D12_ROOT_PARAMETER_TYPE_SRV, D3D12_ROOT_PARAMETER_TYPE_UAV);
    let range = |kind, count, base| D3D12_DESCRIPTOR_RANGE { RangeType: kind, NumDescriptors: count, BaseShaderRegister: base, RegisterSpace: 2, OffsetInDescriptorsFromTableStart: u32::MAX };
    let ranges = [range(D3D12_DESCRIPTOR_RANGE_TYPE_SRV, 2, 2), range(D3D12_DESCRIPTOR_RANGE_TYPE_UAV, 5, 1)];
    let all = [
        D3D12_ROOT_PARAMETER {
            ParameterType: D3D12_ROOT_PARAMETER_TYPE_32BIT_CONSTANTS,
            Anonymous: D3D12_ROOT_PARAMETER_0 { Constants: D3D12_ROOT_CONSTANTS { ShaderRegister: 0, RegisterSpace: 0, Num32BitValues: 20 } },
            ShaderVisibility: D3D12_SHADER_VISIBILITY_ALL,
        },
        root(D3D12_ROOT_PARAMETER_TYPE_CBV, 128, 1),
        root(srv, 252, 1),
        root(srv, 128, 1),
        root(srv, 248, 1),
        root(srv, 249, 1),
        root(srv, 250, 1),
        root(srv, 0, 2),
        root(srv, 1, 2),
        root(uav, 0, 2),
        D3D12_ROOT_PARAMETER {
            ParameterType: D3D12_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE,
            Anonymous: D3D12_ROOT_PARAMETER_0 { DescriptorTable: D3D12_ROOT_DESCRIPTOR_TABLE { NumDescriptorRanges: 2, pDescriptorRanges: ranges.as_ptr() } },
            ShaderVisibility: D3D12_SHADER_VISIBILITY_ALL,
        },
    ];
    let desc = D3D12_ROOT_SIGNATURE_DESC { NumParameters: all.len() as u32, pParameters: all.as_ptr(), Flags: D3D12_ROOT_SIGNATURE_FLAG_CBV_SRV_UAV_HEAP_DIRECTLY_INDEXED, ..Default::default() };
    let mut blob: Option<ID3DBlob> = None;
    // SAFETY: the description lives for the call; the blob is read while it is held.
    unsafe {
        D3D12SerializeRootSignature(&desc, D3D_ROOT_SIGNATURE_VERSION_1, &mut blob, None).unwrap();
        let blob = blob.unwrap();
        d.CreateRootSignature(0, std::slice::from_raw_parts(blob.GetBufferPointer().cast(), blob.GetBufferSize())).unwrap()
    }
}

fn wait_all(l: &ID3D12GraphicsCommandList7) {
    let b = D3D12_RESOURCE_BARRIER { Type: D3D12_RESOURCE_BARRIER_TYPE_UAV, ..Default::default() };
    // SAFETY: a barrier for all memory.
    unsafe { l.ResourceBarrier(&[b]) };
}

/// A structure of `inputs`, built and kept.
unsafe fn structure(gpu: &Gpu, inputs: D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS) -> ID3D12Resource {
    let own: ID3D12Device5 = gpu.device.cast().unwrap();
    let mut size = D3D12_RAYTRACING_ACCELERATION_STRUCTURE_PREBUILD_INFO::default();
    // SAFETY: what the inputs name lives until the build has run.
    unsafe {
        own.GetRaytracingAccelerationStructurePrebuildInfo(&inputs, &mut size);
        let heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() };
        let desc = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
            Width: size.ResultDataMaxSizeInBytes,
            Height: 1,
            DepthOrArraySize: 1,
            MipLevels: 1,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
            Flags: UAV,
            ..Default::default()
        };
        let mut to: Option<ID3D12Resource> = None;
        gpu.device.CreateCommittedResource(&heap, D3D12_HEAP_FLAG_NONE, &desc, D3D12_RESOURCE_STATE_RAYTRACING_ACCELERATION_STRUCTURE, None, &mut to).unwrap();
        let to = to.unwrap();
        let notes = committed(&gpu.device, D3D12_HEAP_TYPE_DEFAULT, size.ScratchDataSizeInBytes, UAV);
        let desc = D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_DESC {
            DestAccelerationStructureData: to.GetGPUVirtualAddress(),
            Inputs: inputs,
            SourceAccelerationStructureData: 0,
            ScratchAccelerationStructureData: notes.GetGPUVirtualAddress(),
        };
        gpu.run(|l| {
            l.BuildRaytracingAccelerationStructure(&desc, None);
            wait_all(l);
        });
        to
    }
}

#[test]
#[ignore = "a measurement"]
fn two_ways_to_send_the_probes_rays() {
    let (Ok(a), Ok(b)) = (std::env::var("HUSTLER_RAYS_A"), std::env::var("HUSTLER_RAYS_B")) else { return };
    let Some(gpu) = Gpu::get() else { return };
    let d = &gpu.device;
    let mut dice = Dice(0x9e37_79b9_7f4a_7c15);
    // SAFETY: objects of our own, which outlive what the card does with them.
    unsafe {
        let root = signature(d);
        let programs: Vec<ID3D12PipelineState> = [&a, &b]
            .iter()
            .map(|p| {
                let c = std::fs::read(p).unwrap();
                let mut desc = D3D12_COMPUTE_PIPELINE_STATE_DESC {
                    pRootSignature: std::mem::ManuallyDrop::new(Some(root.clone())),
                    CS: D3D12_SHADER_BYTECODE { pShaderBytecode: c.as_ptr().cast(), BytecodeLength: c.len() },
                    ..Default::default()
                };
                let p = d.CreateComputePipelineState(&desc);
                std::mem::ManuallyDrop::drop(&mut desc.pRootSignature);
                p.unwrap_or_else(|e| panic!("{e} {:?}", gpu.complaints()))
            })
            .collect();
        let filled = |b: &[u8]| {
            let r = committed(d, D3D12_HEAP_TYPE_DEFAULT, (b.len() as u64).next_multiple_of(256), UAV);
            gpu.write_buffer(&r, 0, b);
            r
        };
        // Two shapes: ground with hills, and a ball with bumps.
        let shape = |points: Vec<[f32; 3]>, numbers: Vec<u32>, opaque: bool| {
            let c = filled(&points.iter().flatten().flat_map(|f| f.to_le_bytes()).collect::<Vec<u8>>());
            let n = filled(&bytes(&numbers));
            let g = D3D12_RAYTRACING_GEOMETRY_DESC {
                Type: D3D12_RAYTRACING_GEOMETRY_TYPE_TRIANGLES,
                Flags: if opaque { D3D12_RAYTRACING_GEOMETRY_FLAG_OPAQUE } else { D3D12_RAYTRACING_GEOMETRY_FLAG_NONE },
                Anonymous: D3D12_RAYTRACING_GEOMETRY_DESC_0 {
                    Triangles: D3D12_RAYTRACING_GEOMETRY_TRIANGLES_DESC {
                        Transform3x4: 0,
                        IndexFormat: DXGI_FORMAT_R32_UINT,
                        VertexFormat: DXGI_FORMAT_R32G32B32_FLOAT,
                        IndexCount: numbers.len() as u32,
                        VertexCount: points.len() as u32,
                        IndexBuffer: n.GetGPUVirtualAddress(),
                        VertexBuffer: D3D12_GPU_VIRTUAL_ADDRESS_AND_STRIDE { StartAddress: c.GetGPUVirtualAddress(), StrideInBytes: 12 },
                    },
                },
            };
            let inputs = D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS {
                Type: D3D12_RAYTRACING_ACCELERATION_STRUCTURE_TYPE_BOTTOM_LEVEL,
                Flags: D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_PREFER_FAST_TRACE,
                NumDescs: 1,
                DescsLayout: D3D12_ELEMENTS_LAYOUT_ARRAY,
                Anonymous: D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS_0 { pGeometryDescs: &g },
            };
            structure(&gpu, inputs)
        };
        let sheet = |side: u32, at: &mut dyn FnMut(f32, f32) -> [f32; 3]| {
            let points: Vec<[f32; 3]> = (0..(side + 1) * (side + 1)).map(|i| at((i % (side + 1)) as f32 / side as f32, (i / (side + 1)) as f32 / side as f32)).collect();
            let numbers = (0..side * side).flat_map(|q| { let a = q / side * (side + 1) + q % side; [a, a + side + 1, a + 1, a + 1, a + side + 1, a + side + 2] }).collect::<Vec<u32>>();
            (points, numbers)
        };
        let ground = sheet(128, &mut |u, v| [u * 2.0 - 1.0, dice.between(0.0, 0.012), v * 2.0 - 1.0]);
        let ball = sheet(16, &mut |u, v| {
            let (p, q, r) = (u * std::f32::consts::TAU, (v - 0.5) * std::f32::consts::PI, dice.between(0.9, 1.0));
            [r * p.cos() * q.cos(), r * q.sin(), r * p.sin() * q.cos()]
        });
        let shapes = [shape(ground.0, ground.1, true), shape(ball.0.clone(), ball.1.clone(), true), shape(ball.0, ball.1, false)];
        // A scene: ground, and 4,000 things, a quarter of them not opaque.
        let mut scene = |reach: f32, count: u32| {
            let all: Vec<D3D12_RAYTRACING_INSTANCE_DESC> = (0..count)
                .map(|k| {
                    let (which, size, at) = if k == 0 { (0, [reach, reach, reach], [0.0, -2.0, 0.0]) } else {
                        let s = [dice.between(0.3, 4.0), dice.between(0.3, 9.0), dice.between(0.3, 4.0)].map(|v| v * (reach / 150.0).sqrt());
                        (if dice.next() % 4 == 0 { 2 } else { 1 }, s, [dice.between(-reach, reach), dice.between(-2.0, 6.0), dice.between(-reach, reach)])
                    };
                    let mut i = D3D12_RAYTRACING_INSTANCE_DESC { AccelerationStructure: shapes[which].GetGPUVirtualAddress(), ..Default::default() };
                    (0..3).for_each(|r| { i.Transform[r * 4 + r] = size[r]; i.Transform[r * 4 + 3] = at[r]; });
                    i._bitfield1 = (k & 0xffffff) | 0xff << 24;
                    i._bitfield2 = k & 0xffffff;
                    i
                })
                .collect();
            // SAFETY: plain numbers.
            let raw = std::slice::from_raw_parts(all.as_ptr().cast::<u8>(), std::mem::size_of_val(&all[..]));
            let list = filled(raw);
            let inputs = D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS {
                Type: D3D12_RAYTRACING_ACCELERATION_STRUCTURE_TYPE_TOP_LEVEL,
                Flags: D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_PREFER_FAST_TRACE,
                NumDescs: count,
                DescsLayout: D3D12_ELEMENTS_LAYOUT_ARRAY,
                Anonymous: D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS_0 { InstanceDescs: list.GetGPUVirtualAddress() },
            };
            structure(&gpu, inputs)
        };
        let scenes = [scene(1500.0, 4000), scene(150.0, 4000), scene(150.0, 1500)];
        // What a thing is made of: most of it stops a ray, the rest are the title's sheets, borders, layers and water.
        let of: Vec<u32> = (0..4096).flat_map(|_| {
            let kind = [0, 0, 0, 0x1000, 0x800, 0x4000, 0x20000, 0x8000, 0x200, 0x2000][dice.next() as usize % 10] | if dice.next() % 8 == 0 { 0xffc0_0000 } else { 0 };
            let mut m = [0u32; 29];
            m[0] = kind;
            m
        }).collect();
        let materials = filled(&bytes(&of));
        let float = |v: f32| v.to_bits();
        let mut p = vec![0u32; 1024];
        for (at, v) in [(0x4c, 7), (0x64, float(0.02)), (0x74, 5), (0x78, 1), (0xa0, float(20.0)), (0xa4, float(100.0)), (0x110, float(0.02)), (0x114, float(0.2)), (0x118, float(1.0)), (0x1cc, float(0.1)), (0x1ec, float(0.05))] {
            p[at / 4] = v;
        }
        let parameters = filled(&bytes(&p));
        let mut g = vec![0u32; 1024];
        for (at, v) in [(1032, 24), (1036, 12), (1420, 16), (1424, 8), (1836, 4), (1840, 3), (1992, float(150.0))] {
            g[at / 4] = v;
        }
        for (l, reach) in [10.0f32, 30.0, 90.0, 270.0].into_iter().enumerate() {
            (g[(1052 + 16 * l) / 4], g[(1212 + 16 * l) / 4], g[(1292 + 16 * l) / 4]) = (float(reach / 12.0), float(1.0 / reach), float(2.0 / reach));
        }
        for (l, reach) in [40.0f32, 160.0, 640.0].into_iter().enumerate() {
            (g[(1600 + 16 * l) / 4], g[(1680 + 16 * l) / 4]) = (float(1.0 / reach), float(2.0 / reach));
        }
        let grid = filled(&bytes(&g));
        let mut c = vec![0u32; 64];
        for (at, v) in [(16, 1.0), (32, 0.6), (48, 1.0), (76, 1.0 / 2048.0), (80, 1.0 / 1024.0)] {
            c[at / 4] = float(v);
        }
        let camera = filled(&bytes(&c));
        let count = PROBES * RAYS;
        let ids = (PROBES * 128) as usize;
        let info: Vec<u32> = (0..PROBES).flat_map(|_| {
            let flags = [8, 8, 8, 9, 0, 1, 12, 4][dice.next() as usize % 8];
            let depth = 1.0 * 200f32.powf(dice.part());
            [dice.next() % 2048 | (dice.next() % 1024) << 13 | flags << 26, float(depth), if dice.next() % 5 == 0 { 0x0300_0000 } else { 0x0100_0000 }]
        }).collect();
        let probes = filled(&bytes(&info));
        let ways: Vec<u32> = (0..ids).map(|_| dice.next() & 0x3ff_ffff).collect();
        let codes = filled(&bytes(&ways));
        let lengths = filled(&(0..ids).flat_map(|_| [0u16, 0x2e66, 0x3266, 0x3800][dice.next() as usize % 4].to_le_bytes()).collect::<Vec<u8>>());
        // The rays in the order of where they go, as the title sorts them.
        let mut order: Vec<u32> = (0..PROBES).flat_map(|p| (0..RAYS).map(move |r| p | (r * 2 + 1) << 16)).collect();
        order.sort_by_key(|s| { let w = ways[((s & 0xffff) * 128 + (s >> 16)) as usize]; ((w >> 10 & 7) << 3 | w >> 23 & 7, s & 0xffff) });
        let slots = filled(&bytes(&order));
        let groups = count.div_ceil(LANES);
        let heads = filled(&bytes(&(0..groups).map(|n| (count - n * LANES).min(LANES) << 27 | n * LANES).collect::<Vec<u32>>()));
        let (header, length, probe) = (100u32, 101u32, 102u32);
        let mut t = vec![0u32; 64];
        (t[2], t[4], t[7]) = (header, length, probe);
        let table = filled(&bytes(&t));
        // What it writes: name, bytes, format, bytes of one.
        let outs: Vec<(&str, u64, DXGI_FORMAT, u32)> = vec![
            ("cells", 27648, DXGI_FORMAT_R8_UINT, 1),
            ("records", 12 * ids as u64, DXGI_FORMAT_R32_UINT, 4),
            ("coarse cells", 6144, DXGI_FORMAT_R8_UINT, 1),
            ("bins", 2 * ids as u64, DXGI_FORMAT_R16_UINT, 2),
            ("layers", 4 * ids as u64, DXGI_FORMAT_R32_UINT, 4),
        ];
        let made: Vec<ID3D12Resource> = outs.iter().map(|o| committed(d, D3D12_HEAP_TYPE_DEFAULT, o.1.next_multiple_of(256), UAV)).collect();
        let counts = committed(d, D3D12_HEAP_TYPE_DEFAULT, 256 << 10, UAV);
        let heap: ID3D12DescriptorHeap = d
            .CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC { Type: D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV, NumDescriptors: 1_000_000, Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE, NodeMask: 0 })
            .unwrap();
        let step = d.GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV) as usize;
        let place = |n: u32| D3D12_CPU_DESCRIPTOR_HANDLE { ptr: heap.GetCPUDescriptorHandleForHeapStart().ptr + n as usize * step };
        let read = |n: u32, r: &ID3D12Resource, format, many: usize| {
            let raw = format == DXGI_FORMAT_R32_TYPELESS;
            let v = D3D12_SHADER_RESOURCE_VIEW_DESC {
                Format: format,
                ViewDimension: D3D12_SRV_DIMENSION_BUFFER,
                Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
                Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 {
                    Buffer: D3D12_BUFFER_SRV { FirstElement: 0, NumElements: many as u32, StructureByteStride: 0, Flags: if raw { D3D12_BUFFER_SRV_FLAG_RAW } else { D3D12_BUFFER_SRV_FLAG_NONE } },
                },
            };
            d.CreateShaderResourceView(r, Some(&v), place(n));
        };
        read(0, &codes, DXGI_FORMAT_R32_UINT, ids);
        read(1, &slots, DXGI_FORMAT_R32_UINT, order.len());
        read(header, &heads, DXGI_FORMAT_R32_UINT, groups as usize);
        read(length, &lengths, DXGI_FORMAT_R16_FLOAT, ids);
        read(probe, &probes, DXGI_FORMAT_R32_TYPELESS, info.len());
        for (n, (o, r)) in outs.iter().zip(&made).enumerate() {
            let v = D3D12_UNORDERED_ACCESS_VIEW_DESC {
                Format: o.2,
                ViewDimension: D3D12_UAV_DIMENSION_BUFFER,
                Anonymous: D3D12_UNORDERED_ACCESS_VIEW_DESC_0 { Buffer: D3D12_BUFFER_UAV { NumElements: (o.1 / u64::from(o.3)) as u32, ..Default::default() } },
            };
            d.CreateUnorderedAccessView(r, None, Some(&v), place(2 + n as u32));
        }
        let mut queries: Option<ID3D12QueryHeap> = None;
        d.CreateQueryHeap(&D3D12_QUERY_HEAP_DESC { Type: D3D12_QUERY_HEAP_TYPE_TIMESTAMP, Count: 2, NodeMask: 0 }, &mut queries).unwrap();
        let queries = queries.unwrap();
        let times = committed(d, D3D12_HEAP_TYPE_DEFAULT, 16, D3D12_RESOURCE_FLAG_NONE);
        let rate = gpu.queue.GetTimestampFrequency().unwrap() as f64;
        let run = |which: usize| {
            gpu.run(|l| {
                l.SetDescriptorHeaps(&[Some(heap.clone())]);
                l.SetComputeRootSignature(&root);
                l.SetPipelineState(&programs[which]);
                l.SetComputeRoot32BitConstants(0, 20, [0u32; 20].as_ptr().cast(), 0);
                l.SetComputeRootConstantBufferView(1, parameters.GetGPUVirtualAddress());
                for (n, r) in [&table, &camera, &scenes[0], &scenes[1], &scenes[2], &grid, &materials].iter().enumerate() {
                    l.SetComputeRootShaderResourceView(2 + n as u32, r.GetGPUVirtualAddress());
                }
                l.SetComputeRootUnorderedAccessView(9, counts.GetGPUVirtualAddress());
                l.SetComputeRootDescriptorTable(10, heap.GetGPUDescriptorHandleForHeapStart());
                wait_all(l);
                l.EndQuery(&queries, D3D12_QUERY_TYPE_TIMESTAMP, 0);
                l.Dispatch(groups, 1, 1);
                wait_all(l);
                l.EndQuery(&queries, D3D12_QUERY_TYPE_TIMESTAMP, 1);
                l.ResolveQueryData(&queries, D3D12_QUERY_TYPE_TIMESTAMP, 0, 2, &times, 0);
            });
            let t: Vec<u64> = gpu.read_buffer(&times, 0, 16).chunks(8).map(|b| u64::from_le_bytes(b.try_into().unwrap())).collect();
            (t[1] - t[0]) as f64 / rate * 1e3
        };
        // First: the same?
        let mut said: Vec<Vec<Vec<u8>>> = Vec::new();
        for which in [0, 1, 0] {
            outs.iter().zip(&made).for_each(|(o, r)| gpu.write_buffer(r, 0, &vec![0u8; o.1 as usize]));
            gpu.write_buffer(&counts, 0, &vec![0u8; 256 << 10]);
            run(which);
            let mut all: Vec<Vec<u8>> = outs.iter().zip(&made).map(|(o, r)| gpu.read_buffer(r, 0, o.1)).collect();
            all.push(gpu.read_buffer(&counts, 0, 256 << 10));
            said.push(all);
        }
        let word = |b: &[u8], n: usize| u32::from_le_bytes(b[4 * n..4 * n + 4].try_into().unwrap());
        let sent: Vec<usize> = order.iter().map(|s| ((s & 0xffff) * 128 + (s >> 16)) as usize).collect();
        let part = |f: &dyn Fn(usize) -> bool| sent.iter().filter(|&&i| f(i)).count() as f64 * 100.0 / sent.len() as f64;
        let records = &said[0][1];
        println!(
            "{} rays in {groups} groups: {:.1}% hit, {:.1}% behind the near scene, {:.1}% seen, {:.1}% in water, {:.1}% through a sheet, {:.1}% through a layer",
            sent.len(), part(&|i| word(records, 3 * i + 2) >> 31 == 1), part(&|i| word(records, 3 * i + 2) >> 29 & 1 == 1), part(&|i| word(records, 3 * i + 2) >> 28 & 1 == 1),
            part(&|i| word(records, 3 * i) >> 27 != 31), part(&|i| word(records, 3 * i) >> 15 & 1 == 1), part(&|i| word(&said[0][4], i) != 0)
        );
        for (n, name) in outs.iter().map(|o| o.0).chain(["counts"]).enumerate() {
            let other = |x: usize, y: usize| said[x][n].iter().zip(&said[y][n]).filter(|(a, b)| a != b).count();
            println!("{name:13} {:8} bytes, not zero {:8}; A and B differ in {:6}, A and A again in {}", said[0][n].len(), said[0][n].iter().filter(|b| **b != 0).count(), other(0, 1), other(0, 2));
        }
        let mut shown = 0;
        let mut by = [0usize; 3];
        for &i in &sent {
            let (x, y) = ([0, 1, 2].map(|k| word(&said[0][1], 3 * i + k)), [0, 1, 2].map(|k| word(&said[1][1], 3 * i + k)));
            (0..3).for_each(|k| by[k] += usize::from(x[k] != y[k]));
            if x != y && shown < 12 {
                shown += 1;
                println!("  ray {i}: {x:08x?} against {y:08x?}");
            }
        }
        println!("rays with another first, second, third word: {by:?} of {}", sent.len());
        // Then: how long?
        let mut took = [Vec::new(), Vec::new()];
        for round in 0..60 {
            for k in 0..2 {
                let which = (k + round) % 2;
                took[which].push(run(which));
            }
        }
        took.iter_mut().for_each(|t| t.sort_by(f64::total_cmp));
        for (name, t) in ["A", "B"].iter().zip(&took) {
            println!("{name}: middle {:.4} ms, least {:.4}, a quarter under {:.4}, a quarter over {:.4}", t[30], t[0], t[15], t[45]);
        }
        println!("B takes {:+.1}% (middle), {:+.1}% (least)", (took[1][30] / took[0][30] - 1.0) * 100.0, (took[1][0] / took[0][0] - 1.0) * 100.0);
        let mut said = gpu.complaints();
        said.dedup();
        println!("{:?}", said.iter().take(4).collect::<Vec<_>>());
    }
}
