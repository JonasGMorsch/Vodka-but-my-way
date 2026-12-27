//! Times for people: what a small triangle costs the card in a pass into six targets, by whether it is seen, by what its corners hand on and by the pixel program (a
//! measurement). 12/27/2026: in the game's geometry pass a triangle costs 1.8 ns, in passes of depth alone 0.05; one in four is of something nobody sees.
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::core::Interface;

use super::draws_cost::signature;
use super::pipelines::Stream;
use super::pipelines::tests::compiled;
use super::testgpu::{Gpu, committed};

const W: u32 = 1920;
const H: u32 = 1088;
const GROUPS: u32 = 8192;

#[test]
#[ignore = "a measurement"]
fn what_a_small_triangle_costs() {
    measure(false, false);
}

/// The same triangles in eight parts, with between them what stands between two of our lists ([`super::layouts::a_border`]), in the kinds of targets the game has.
#[test]
#[ignore = "a measurement"]
fn what_a_border_costs() {
    measure(true, false);
}

/// Many small draws with the same pipelines in different orders: what a change of pipeline costs where draws take their time, as in the geometry pass (12/27/2026: 4,874
/// draws of it change their programs 1,308 times, and would 162 times if each list were sorted). Mesh draws told directly, or by numbers alone; nothing else.
#[test]
#[ignore = "a measurement"]
fn what_a_change_costs() {
    measure(true, true);
}

fn measure(borders: bool, changes: bool) {
    let Some(gpu) = Gpu::get() else { return };
    let d = &gpu.device;
    let device: ID3D12Device2 = d.cast().unwrap();
    let root = signature(d);
    let code = |bytes: &Vec<u8>| D3D12_SHADER_BYTECODE { pShaderBytecode: bytes.as_ptr().cast(), BytecodeLength: bytes.len() };
    let taken = |n: u32| (0..n).map(|i| format!("float4 a{i} : TEXCOORD{i}; ")).collect::<String>();
    // A sheet of 8 by 8 squares of `size` pixels a group, laid side by side.
    // `cull`: 0 nothing, 1 every triangle is said to be culled, 2 three in four are, 4 three in four groups say that they have nothing.
    let mesh = |n: u32, size: f32, cull: u32| {
        let put: String = (0..n).map(|i| format!("v[i].a{i} = float4(p, i, {i}); ")).collect();
        compiled(
            "ms_6_5",
            &format!(
                "struct V {{ float4 at : SV_Position; {} }}; struct C {{ bool c : SV_CullPrimitive; }};
                [outputtopology(\"triangle\")] [numthreads(128, 1, 1)]
                void main(uint i : SV_GroupIndex, uint g : SV_GroupID, out vertices V v[81], out indices uint3 t[128]{}) {{
                    bool none = {cull} == 3 || ({cull} == 4 && g % 4 != 0);
                    SetMeshOutputCounts(none ? 0 : 81, none ? 0 : 128); {}
                    uint across = {W} / {}; float2 o = float2(g % across, g / across % ({H} / {})) * {};
                    uint q = i / 2, a = q / 8 * 9 + q % 8; t[i] = i & 1 ? uint3(a + 1, a + 10, a + 9) : uint3(a, a + 1, a + 9);
                    if (i < 81 && !none) {{
                        float2 p = o + float2(i % 9, i / 9) * {size};
                        v[i].at = float4(p.x * 2 / {W} - 1, 1 - p.y * 2 / {H}, 0.5, 1); {put}
                    }}
                }}",
                taken(n),
                if cull == 1 || cull == 2 { ", out primitives C c[128]" } else { "" },
                if cull == 1 || cull == 2 { format!("c[i].c = {cull} == 1 || i % 4;") } else { String::new() },
                (8.0 * size).ceil(),
                (8.0 * size).ceil(),
                (8.0 * size).ceil(),
            ),
        )
    };
    let pixel = |n: u32, turns: u32| {
        let sum: String = (0..n).map(|i| format!(" + v.a{i}")).collect();
        compiled(
            "ps_6_5",
            &format!(
                "struct V {{ float4 at : SV_Position; {} }}; struct O {{ float4 t[6] : SV_Target; }};
                O main(V v) {{
                    float4 s = 0{sum};
                    [unroll] for (uint k = 0; k < {turns}; ++k) s = s.yzwx * s + float4(0.1, 0.2, 0.3, 0.4) * k;
                    O o; for (uint i = 0; i < 6; ++i) o.t[i] = s * (i + 1); return o;
                }}",
                taken(n)
            ),
        )
    };
    // SAFETY: plain creations and lists of our own, run to their end.
    unsafe {
        let texture = |format: DXGI_FORMAT, flags: D3D12_RESOURCE_FLAGS, state: D3D12_RESOURCE_STATES, depth: f32| -> ID3D12Resource {
            let desc = D3D12_RESOURCE_DESC {
                Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
                Width: W.into(),
                Height: H,
                DepthOrArraySize: 1,
                MipLevels: 1,
                Format: format,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                Flags: flags,
                ..Default::default()
            };
            let mut clear = D3D12_CLEAR_VALUE { Format: format, ..Default::default() };
            clear.Anonymous.DepthStencil = D3D12_DEPTH_STENCIL_VALUE { Depth: depth, Stencil: 0 };
            let heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() };
            let mut r: Option<ID3D12Resource> = None;
            let clear = (state == D3D12_RESOURCE_STATE_DEPTH_WRITE).then_some(&clear as *const _);
            d.CreateCommittedResource(&heap, D3D12_HEAP_FLAG_NONE, &desc, state, clear, &mut r).unwrap();
            r.unwrap()
        };
        let heap = |kind, n| -> ID3D12DescriptorHeap {
            d.CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC { Type: kind, NumDescriptors: n, ..Default::default() }).unwrap()
        };
        let (rtvs, dsvs) = (heap(D3D12_DESCRIPTOR_HEAP_TYPE_RTV, 6), heap(D3D12_DESCRIPTOR_HEAP_TYPE_DSV, 1));
        let step = d.GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_RTV) as usize;
        let first = rtvs.GetCPUDescriptorHandleForHeapStart();
        let views: Vec<_> = (0..6).map(|i| D3D12_CPU_DESCRIPTOR_HANDLE { ptr: first.ptr + i * step }).collect();
        let kinds: [DXGI_FORMAT; 6] = if borders {
            [DXGI_FORMAT_R8G8B8A8_UNORM_SRGB, DXGI_FORMAT_R8G8B8A8_UNORM, DXGI_FORMAT_R16G16_FLOAT, DXGI_FORMAT_R10G10B10A2_UNORM, DXGI_FORMAT_R8G8B8A8_UNORM, DXGI_FORMAT_R16G16B16A16_FLOAT]
        } else {
            [DXGI_FORMAT_R8G8B8A8_UNORM; 6]
        };
        let targets: Vec<_> = views
            .iter()
            .zip(kinds)
            .map(|(v, kind)| {
                let t = texture(kind, D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET, D3D12_RESOURCE_STATE_RENDER_TARGET, 0.0);
                d.CreateRenderTargetView(&t, None, *v);
                t
            })
            .collect();
        let depth = texture(DXGI_FORMAT_D32_FLOAT, D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL, D3D12_RESOURCE_STATE_DEPTH_WRITE, 1.0);
        let dsv = dsvs.GetCPUDescriptorHandleForHeapStart();
        d.CreateDepthStencilView(&depth, None, dsv);
        let (mut times, mut counts): (Option<ID3D12QueryHeap>, Option<ID3D12QueryHeap>) = (None, None);
        d.CreateQueryHeap(&D3D12_QUERY_HEAP_DESC { Type: D3D12_QUERY_HEAP_TYPE_TIMESTAMP, Count: 2, NodeMask: 0 }, &mut times).unwrap();
        d.CreateQueryHeap(&D3D12_QUERY_HEAP_DESC { Type: D3D12_QUERY_HEAP_TYPE_PIPELINE_STATISTICS1, Count: 1, NodeMask: 0 }, &mut counts).unwrap();
        let (times, counts) = (times.unwrap(), counts.unwrap());
        let answers = committed(d, D3D12_HEAP_TYPE_DEFAULT, 256, D3D12_RESOURCE_FLAG_NONE);
        let rate = gpu.queue.GetTimestampFrequency().unwrap() as f64;
        let mut plain = 0.0;
        let made = |ms: &Vec<u8>, ps: &Vec<u8>| -> ID3D12PipelineState {
            let mut s = Stream::default();
            s.add(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_ROOT_SIGNATURE, root.as_raw());
            s.add(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_MS, code(&ms));
            s.add(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_PRIMITIVE_TOPOLOGY, D3D12_PRIMITIVE_TOPOLOGY_TYPE_TRIANGLE);
            s.add(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_PS, code(&ps));
            s.add(
                D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_RASTERIZER,
                D3D12_RASTERIZER_DESC { FillMode: D3D12_FILL_MODE_SOLID, CullMode: D3D12_CULL_MODE_NONE, DepthClipEnable: true.into(), ..Default::default() },
            );
            let test = D3D12_DEPTH_STENCIL_DESC1 {
                DepthEnable: true.into(),
                DepthWriteMask: D3D12_DEPTH_WRITE_MASK_ALL,
                DepthFunc: D3D12_COMPARISON_FUNC_LESS_EQUAL,
                ..Default::default()
            };
            s.add(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_DEPTH_STENCIL1, test);
            s.add(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_DEPTH_STENCIL_FORMAT, DXGI_FORMAT_D32_FLOAT);
            let mut formats = D3D12_RT_FORMAT_ARRAY { NumRenderTargets: 6, ..Default::default() };
            formats.RTFormats[..6].copy_from_slice(&kinds);
            s.add(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_RENDER_TARGET_FORMATS, formats);
            s.add(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_SAMPLE_DESC, DXGI_SAMPLE_DESC { Count: 1, Quality: 0 });
            let desc = D3D12_PIPELINE_STATE_STREAM_DESC { SizeInBytes: size_of_val(&s.0[..]), pPipelineStateSubobjectStream: s.0.as_mut_ptr().cast() };
            device.CreatePipelineState(&desc).unwrap()
        };
        if changes {
            const DRAWS: u32 = 3200;
            const KINDS: usize = 16;
            let said = [D3D12_INDIRECT_ARGUMENT_DESC { Type: D3D12_INDIRECT_ARGUMENT_TYPE_DISPATCH_MESH, ..Default::default() }];
            let of = D3D12_COMMAND_SIGNATURE_DESC { ByteStride: 12, NumArgumentDescs: 1, pArgumentDescs: said.as_ptr(), NodeMask: 0 };
            let mut own: Option<ID3D12CommandSignature> = None;
            d.CreateCommandSignature(&of, None, &mut own).unwrap();
            let own = own.unwrap();
            let numbers = committed(d, D3D12_HEAP_TYPE_DEFAULT, 64 << 10, D3D12_RESOURCE_FLAG_NONE);
            for (groups, size, turns) in [(1u32, 1.0f32, 40u32), (4, 1.0, 40), (4, 3.0, 40), (4, 1.0, 160)] {
                let bytes: Vec<u8> = (0..DRAWS).flat_map(|_| [groups, 1, 1]).flat_map(u32::to_le_bytes).collect();
                gpu.write_buffer(&numbers, 0, &bytes);
                // Sixteen that differ in what the corners hand on and in the pixel program.
                let all: Vec<_> = (0..KINDS as u32)
                    .map(|k| {
                        let handed = 4 + k % 8;
                        made(&mesh(handed, size, 0).unwrap(), &pixel(handed, turns + k).unwrap())
                    })
                    .collect();
                for indirect in [false, true] {
                    // How many draws in a row have the same pipeline.
                    for row in [DRAWS / KINDS as u32, 32, 8, 4, 2, 1] {
                        let mut took: Vec<f64> = (0..9)
                            .map(|_| {
                                gpu.run(|l| {
                                    l.ClearDepthStencilView(dsv, D3D12_CLEAR_FLAG_DEPTH, 1.0, 0, None);
                                    l.OMSetRenderTargets(6, Some(views.as_ptr()), false, Some(&dsv));
                                    l.RSSetViewports(&[D3D12_VIEWPORT { Width: W as f32, Height: H as f32, MaxDepth: 1.0, ..Default::default() }]);
                                    l.RSSetScissorRects(&[windows::Win32::Foundation::RECT { left: 0, top: 0, right: W as i32, bottom: H as i32 }]);
                                    l.SetGraphicsRootSignature(&root);
                                    l.EndQuery(&times, D3D12_QUERY_TYPE_TIMESTAMP, 0);
                                    for n in 0..DRAWS {
                                        if n % row == 0 {
                                            l.SetPipelineState(&all[(n / row) as usize % KINDS]);
                                        }
                                        if indirect {
                                            l.ExecuteIndirect(&own, 1, &numbers, u64::from(n) * 12, None, 0);
                                        } else {
                                            l.DispatchMesh(groups, 1, 1);
                                        }
                                    }
                                    l.EndQuery(&times, D3D12_QUERY_TYPE_TIMESTAMP, 1);
                                    l.ResolveQueryData(&times, D3D12_QUERY_TYPE_TIMESTAMP, 0, 2, &answers, 0);
                                });
                                let a = gpu.read_buffer(&answers, 0, 16);
                                let t = a.as_ptr().cast::<[u64; 2]>().read_unaligned();
                                (t[1] - t[0]) as f64 / rate * 1e9
                            })
                            .collect();
                        took.sort_by(f64::total_cmp);
                        if row == DRAWS / KINDS as u32 {
                            plain = took[4];
                        }
                        let more = f64::from(DRAWS / row) - KINDS as f64;
                        println!(
                            "{groups} groups, side {size}, {turns} turns, {}, {row:3} in a row: {:.3} ms, {:4.0} ns a draw, {:4.0} ns a change",
                            if indirect { "by numbers" } else { "told      " },
                            took[4] / 1e6,
                            took[4] / f64::from(DRAWS),
                            if more > 0.0 { (took[4] - plain) / more } else { 0.0 }
                        );
                    }
                }
            }
            println!("{:?}", gpu.complaints());
            return;
        }
        println!("size: pixels a triangle's side; {} triangles each", GROUPS * 128);
        let sizes = [(1u32, 4u32), (11, 4), (1, 80), (11, 80)].into_iter().flat_map(|(h, t)| [1.0f32, 1.5, 3.0].map(|s| (h, t, s, 0u32)));
        let values = [2u32, 4, 6, 8, 11, 14].map(|h| (h, 40u32, 1.5f32, 0u32));
        let culled = [1u32, 2].into_iter().flat_map(|c| [4u32, 11].map(|h| (h, 40u32, 1.5f32, c)));
        let all: Vec<_> = if borders { vec![(8, 40, 1.5, 0), (8, 40, 3.0, 0)] } else { sizes.chain(values).chain(culled).collect() };
        let ways: &[(u32, u32)] = if borders { &[(1, 0), (8, 0), (8, 1), (8, 2), (8, 3), (8, 4), (8, 5), (8, 6), (8, 0)] } else { &[(1, 0)] };
        for (handed, turns, size, cull) in all {
            let Some(ps) = pixel(handed, turns) else { return };
            {
                let ms = mesh(handed, size, cull).unwrap();
                let pipeline = made(&ms, &ps);
                for (seen, &(parts, how)) in [true, false].into_iter().flat_map(|seen| ways.iter().map(move |w| (seen, w))) {
                    let mut took: Vec<(f64, D3D12_QUERY_DATA_PIPELINE_STATISTICS1)> = (0..9)
                        .map(|_| {
                            gpu.run(|l| {
                                l.ClearDepthStencilView(dsv, D3D12_CLEAR_FLAG_DEPTH, if seen { 1.0 } else { 0.0 }, 0, None);
                                l.OMSetRenderTargets(6, Some(views.as_ptr()), false, Some(&dsv));
                                l.RSSetViewports(&[D3D12_VIEWPORT { Width: W as f32, Height: H as f32, MaxDepth: 1.0, ..Default::default() }]);
                                l.RSSetScissorRects(&[windows::Win32::Foundation::RECT { left: 0, top: 0, right: W as i32, bottom: H as i32 }]);
                                l.SetGraphicsRootSignature(&root);
                                l.SetPipelineState(&pipeline);
                                l.BeginQuery(&counts, D3D12_QUERY_TYPE_PIPELINE_STATISTICS1, 0);
                                l.EndQuery(&times, D3D12_QUERY_TYPE_TIMESTAMP, 0);
                                for part in 0..parts {
                                    if part != 0 && how != 0 {
                                        let colours: Vec<usize> = targets.iter().map(|t| t.as_raw() as usize).collect();
                                        super::layouts::a_border(l, &colours, depth.as_raw() as usize, how);
                                    }
                                    l.DispatchMesh(GROUPS / parts, 1, 1);
                                }
                                l.EndQuery(&times, D3D12_QUERY_TYPE_TIMESTAMP, 1);
                                l.EndQuery(&counts, D3D12_QUERY_TYPE_PIPELINE_STATISTICS1, 0);
                                l.ResolveQueryData(&times, D3D12_QUERY_TYPE_TIMESTAMP, 0, 2, &answers, 0);
                                l.ResolveQueryData(&counts, D3D12_QUERY_TYPE_PIPELINE_STATISTICS1, 0, 1, &answers, 16);
                            });
                            let a = gpu.read_buffer(&answers, 0, 256);
                            let t = a.as_ptr().cast::<[u64; 2]>().read_unaligned();
                            ((t[1] - t[0]) as f64 / rate * 1e9, a.as_ptr().add(16).cast::<D3D12_QUERY_DATA_PIPELINE_STATISTICS1>().read_unaligned())
                        })
                        .collect();
                    took.sort_by(|a, b| a.0.total_cmp(&b.0));
                    let (ns, c) = &took[4];
                    if borders {
                        if how == 0 && parts == 8 {
                            plain = *ns;
                        }
                        println!("size {size}, {}, {parts} parts, between them {how}: {:.3} ms, {:.1} us a border", if seen { "seen" } else { "hidden" }, ns / 1e6, (ns - plain) / 7e3);
                        continue;
                    }
                    println!(
                        "corners hand on {handed:2}, pixels {turns:2} turns, size {size}, cull {cull}: {} {:6.3} ms, {:6.3} ns a triangle, {:5.2} pixels shaded a triangle",
                        if seen { "seen  " } else { "hidden" },
                        ns / 1e6,
                        ns / f64::from(GROUPS * 128),
                        c.PSInvocations as f64 / f64::from(GROUPS * 128)
                    );
                }
            }
        }
        drop(targets);
    }
    let said = gpu.complaints();
    assert!(said.is_empty(), "{}", said.join(" | "));
}
