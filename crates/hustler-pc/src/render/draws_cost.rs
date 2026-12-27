//! Times for people: what a draw costs the card before it draws anything (a measurement, not a test of anything). 12/27/2026: the pass into the engine's six
//! targets has some 5,700 draws in 5.5 ms, four in five with numbers the card reads for itself, and a third of those with no groups at all.
use windows::Win32::Graphics::Direct3D::ID3DBlob;
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::core::Interface;

use super::pipelines::Stream;
use super::pipelines::tests::compiled;
use super::testgpu::{Gpu, committed};

const EACH: u32 = 2000;
const ROOTS: u32 = 20;
const PIPELINES: usize = 8;

pub(super) fn signature(device: &ID3D12Device) -> ID3D12RootSignature {
    let all: Vec<_> = (0..=ROOTS)
        .map(|n| D3D12_ROOT_PARAMETER {
            ParameterType: if n == ROOTS { D3D12_ROOT_PARAMETER_TYPE_SRV } else { D3D12_ROOT_PARAMETER_TYPE_CBV },
            Anonymous: D3D12_ROOT_PARAMETER_0 { Descriptor: D3D12_ROOT_DESCRIPTOR { ShaderRegister: if n == ROOTS { 0 } else { n }, RegisterSpace: 0 } },
            ShaderVisibility: D3D12_SHADER_VISIBILITY_ALL,
        })
        .collect();
    let desc = D3D12_ROOT_SIGNATURE_DESC { NumParameters: ROOTS + 1, pParameters: all.as_ptr(), ..Default::default() };
    let mut blob: Option<ID3DBlob> = None;
    // SAFETY: the description lives for the call; the blob is read while it is held.
    unsafe {
        D3D12SerializeRootSignature(&desc, D3D_ROOT_SIGNATURE_VERSION_1, &mut blob, None).unwrap();
        let blob = blob.unwrap();
        device.CreateRootSignature(0, std::slice::from_raw_parts(blob.GetBufferPointer().cast(), blob.GetBufferSize())).unwrap()
    }
}

#[test]
#[ignore = "a measurement"]
fn what_a_draw_costs() {
    let Some(gpu) = Gpu::get() else { return };
    let d = &gpu.device;
    let device: ID3D12Device2 = d.cast().unwrap();
    let root = signature(d);
    let code = |bytes: &Vec<u8>| D3D12_SHADER_BYTECODE { pShaderBytecode: bytes.as_ptr().cast(), BytecodeLength: bytes.len() };
    let uses: String = (0..ROOTS).map(|n| format!("cbuffer C{n} : register(b{n}) {{ float4 c{n}; }};\n")).collect();
    let sum: String = (0..ROOTS).map(|n| format!(" + c{n}.x")).collect();
    let Some(pixel) = compiled("ps_6_5", &format!("{uses} float4 main(float4 at : SV_Position) : SV_Target {{ return at.x{sum}; }}")) else { return };
    let mesh_of = |payload: bool| -> Vec<Vec<u8>> {
        let taken = if payload { "in payload P p, " } else { "" };
        (0..PIPELINES)
        .map(|n| {
            let source = format!(
                "{uses} struct P {{ uint x; }}; struct V {{ float4 at : SV_Position; }};
                [outputtopology(\"triangle\")] [numthreads(1, 1, 1)] void main({taken}out vertices V v[3], out indices uint3 t[1]) {{
                    SetMeshOutputCounts(3, 1); t[0] = uint3(0, 1, 2);
                    for (uint n = 0; n < 3; ++n) v[n].at = float4((n == 2 ? 0.002 : 0) + {n} * 0.01, n == 1 ? 0.002 : 0, 0.5, 1) + 0.00001 * (0{sum}); }}"
            );
            compiled("ms_6_5", &source).unwrap()
        })
        .collect()
    };
    let (meshes, meshes_told) = (mesh_of(false), mesh_of(true));
    let Some(amplifies) = compiled(
        "as_6_5",
        "ByteAddressBuffer n : register(t0); struct P { uint x; }; groupshared P p;
        [numthreads(1, 1, 1)] void main() { uint3 g = n.Load3(0); p.x = 0; DispatchMesh(g.x, g.y, g.z, p); }",
    ) else {
        return;
    };
    let vertex = compiled("vs_6_5", &format!("{uses} float4 main(uint n : SV_VertexID) : SV_Position {{ return float4(n == 2 ? 0.002 : 0, n == 1 ? 0.002 : 0, 0.5, 1) + 0.00001 * (0{sum}); }}")).unwrap();
    // SAFETY: plain creations and lists of our own, run to their end.
    unsafe {
        let make = |first: D3D12_PIPELINE_STATE_SUBOBJECT_TYPE, mesh: &Vec<u8>, before: Option<&Vec<u8>>| -> ID3D12PipelineState {
            {
                let mut s = Stream::default();
                if let Some(a) = before {
                    s.add(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_AS, code(a));
                }
                s.add(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_ROOT_SIGNATURE, root.as_raw());
                s.add(first, code(mesh));
                s.add(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_PRIMITIVE_TOPOLOGY, D3D12_PRIMITIVE_TOPOLOGY_TYPE_TRIANGLE);
                s.add(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_PS, code(&pixel));
                s.add(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_RASTERIZER, D3D12_RASTERIZER_DESC { FillMode: D3D12_FILL_MODE_SOLID, CullMode: D3D12_CULL_MODE_NONE, ..Default::default() });
                let depth = D3D12_DEPTH_STENCIL_DESC1 { DepthEnable: false.into(), ..Default::default() };
                s.add(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_DEPTH_STENCIL1, depth);
                let mut formats = D3D12_RT_FORMAT_ARRAY { NumRenderTargets: 1, ..Default::default() };
                formats.RTFormats[0] = DXGI_FORMAT_R8G8B8A8_UNORM;
                s.add(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_RENDER_TARGET_FORMATS, formats);
                s.add(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_SAMPLE_DESC, DXGI_SAMPLE_DESC { Count: 1, Quality: 0 });
                let desc = D3D12_PIPELINE_STATE_STREAM_DESC { SizeInBytes: size_of_val(&s.0[..]), pPipelineStateSubobjectStream: s.0.as_mut_ptr().cast() };
                device.CreatePipelineState(&desc).unwrap_or_else(|e| panic!("{e} for {first:?}, before it {}", before.is_some()))
            }
        };
        const MS: D3D12_PIPELINE_STATE_SUBOBJECT_TYPE = D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_MS;
        let pipelines: Vec<ID3D12PipelineState> = meshes.iter().map(|m| make(MS, m, None)).collect();
        let amplified: Vec<ID3D12PipelineState> = meshes_told.iter().map(|m| make(MS, m, Some(&amplifies))).collect();
        let plain = make(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_VS, &vertex, None);
        let argument = D3D12_INDIRECT_ARGUMENT_DESC { Type: D3D12_INDIRECT_ARGUMENT_TYPE_DISPATCH_MESH, ..Default::default() };
        let desc = D3D12_COMMAND_SIGNATURE_DESC { ByteStride: 12, NumArgumentDescs: 1, pArgumentDescs: &argument, NodeMask: 0 };
        let mut indirect: Option<ID3D12CommandSignature> = None;
        d.CreateCommandSignature(&desc, None, &mut indirect).unwrap();
        let indirect = indirect.unwrap();
        let of = |stride: u32, args: &[D3D12_INDIRECT_ARGUMENT_DESC], root: Option<&ID3D12RootSignature>| -> ID3D12CommandSignature {
            let desc = D3D12_COMMAND_SIGNATURE_DESC { ByteStride: stride, NumArgumentDescs: args.len() as u32, pArgumentDescs: args.as_ptr(), NodeMask: 0 };
            let mut s: Option<ID3D12CommandSignature> = None;
            d.CreateCommandSignature(&desc, root, &mut s).unwrap();
            s.unwrap()
        };
        let draw = of(16, &[D3D12_INDIRECT_ARGUMENT_DESC { Type: D3D12_INDIRECT_ARGUMENT_TYPE_DRAW, ..Default::default() }], None);
        // Whether to draw: at 0 yes, at 32 KB no, 8 bytes each.
        let whether = committed(d, D3D12_HEAP_TYPE_DEFAULT, 64 << 10, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS);
        const NO: u64 = 32 << 10;
        gpu.write_buffer(&whether, 0, &(0..EACH).flat_map(|_| 1u64.to_le_bytes()).collect::<Vec<u8>>());
        let strided: Vec<ID3D12CommandSignature> = [16u32, 32, 256].map(|b| of(b, &[argument], None)).into();
        let dispatch = of(12, &[D3D12_INDIRECT_ARGUMENT_DESC { Type: D3D12_INDIRECT_ARGUMENT_TYPE_DISPATCH, ..Default::default() }], None);
        let small = compiled("cs_6_5", "[numthreads(1, 1, 1)] void main() {}").unwrap();
        let mut of_small = D3D12_COMPUTE_PIPELINE_STATE_DESC { pRootSignature: std::mem::ManuallyDrop::new(Some(root.clone())), CS: code(&small), ..Default::default() };
        let little: ID3D12PipelineState = d.CreateComputePipelineState(&of_small).unwrap();
        std::mem::ManuallyDrop::drop(&mut of_small.pRootSignature);
        let cbv = |n: u32| D3D12_INDIRECT_ARGUMENT_DESC {
            Type: D3D12_INDIRECT_ARGUMENT_TYPE_CONSTANT_BUFFER_VIEW,
            Anonymous: D3D12_INDIRECT_ARGUMENT_DESC_0 { ConstantBufferView: D3D12_INDIRECT_ARGUMENT_DESC_0_2 { RootParameterIndex: n } },
        };
        let all_roots: Vec<_> = (0..ROOTS).map(cbv).chain([argument]).collect();
        let six: Vec<_> = (0..6).map(cbv).chain([argument]).collect();
        // (A command: its roots, then the numbers; 176 bytes for all of them, 64 for six.)
        let (whole, some) = (of(176, &all_roots, Some(&root)), of(64, &six, Some(&root)));
        // The numbers: at 0 one group each, at `EMPTY` none.
        const EMPTY: u64 = 64 << 10;
        let numbers = committed(d, D3D12_HEAP_TYPE_DEFAULT, 256 << 10, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS);
        let ones: Vec<u8> = (0..EACH * 3).flat_map(|_| 1u32.to_le_bytes()).collect();
        gpu.write_buffer(&numbers, 0, &ones);
        let none: Vec<u8> = (0..EACH).flat_map(|_| [0u32, 1, 1]).flat_map(u32::to_le_bytes).collect();
        gpu.write_buffer(&numbers, EMPTY, &none);
        let constants = committed(d, D3D12_HEAP_TYPE_DEFAULT, 1 << 20, D3D12_RESOURCE_FLAG_NONE);
        let (va, targets) = (constants.GetGPUVirtualAddress(), committed_target(d));
        let commands = |roots: u32, stride: usize, groups: u32| {
            let all = committed(d, D3D12_HEAP_TYPE_DEFAULT, (stride as u32 * EACH).into(), D3D12_RESOURCE_FLAG_NONE);
            let bytes: Vec<u8> = (0..EACH)
                .flat_map(|n| {
                    let mut c: Vec<u8> = (0..roots).flat_map(|p| (va + u64::from((n * 7 + p) % 4000) * 256).to_le_bytes()).collect();
                    c.extend([groups, 1, 1].iter().flat_map(|w| w.to_le_bytes()));
                    c.resize(stride, 0);
                    c
                })
                .collect();
            gpu.write_buffer(&all, 0, &bytes);
            all
        };
        let (whole_1, whole_0, some_1, some_0) = (commands(ROOTS, 176, 1), commands(ROOTS, 176, 0), commands(6, 64, 1), commands(6, 64, 0));
        let near = committed(d, D3D12_HEAP_TYPE_UPLOAD, 256 << 10, D3D12_RESOURCE_FLAG_NONE);
        let mut p = std::ptr::null_mut();
        near.Map(0, None, Some(&mut p)).unwrap();
        std::ptr::copy_nonoverlapping(ones.as_ptr(), p.cast(), ones.len());
        let here = numbers.GetGPUVirtualAddress();
        let heap: ID3D12DescriptorHeap = d.CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC { Type: D3D12_DESCRIPTOR_HEAP_TYPE_RTV, NumDescriptors: 1, ..Default::default() }).unwrap();
        let onto = heap.GetCPUDescriptorHandleForHeapStart();
        d.CreateRenderTargetView(&targets, None, onto);
        let mut queries: Option<ID3D12QueryHeap> = None;
        d.CreateQueryHeap(&D3D12_QUERY_HEAP_DESC { Type: D3D12_QUERY_HEAP_TYPE_TIMESTAMP, Count: 2, NodeMask: 0 }, &mut queries).unwrap();
        let queries = queries.unwrap();
        let times = committed(d, D3D12_HEAP_TYPE_DEFAULT, 16, D3D12_RESOURCE_FLAG_NONE);
        let rate = gpu.queue.GetTimestampFrequency().unwrap() as f64;

        type L = ID3D12GraphicsCommandList7;
        let roots = |l: &L, n: u32, many: u32| (0..many).for_each(|p| l.SetGraphicsRootConstantBufferView((n + p) % ROOTS, va + u64::from((n * 7 + p) % 4000) * 256));
        let change = |l: &L, n: u32| l.SetPipelineState(&pipelines[n as usize % PIPELINES]);
        let own = |l: &L, n: u32, base: u64| l.ExecuteIndirect(&indirect, 1, &numbers, base + u64::from(n) * 12, None, 0);
        // The same, but the number of commands is the number of groups: none for no groups.
        let counted = |l: &L, n: u32, base: u64| l.ExecuteIndirect(&indirect, 1, &numbers, base + u64::from(n) * 12, &numbers, base + u64::from(n) * 12);
        let ways: Vec<(&str, Box<dyn Fn(&L, u32)>)> = vec![
            ("nothing", Box::new(|_, _| {})),
            ("direct, 1 group", Box::new(|l, _| l.DispatchMesh(1, 1, 1))),
            ("direct, 0 groups", Box::new(|l, _| l.DispatchMesh(0, 1, 1))),
            ("indirect, 1 group", Box::new(|l, n| own(l, n, 0))),
            ("indirect, 0 groups", Box::new(|l, n| own(l, n, EMPTY))),
            ("counted, 1 group", Box::new(|l, n| counted(l, n, 0))),
            ("counted, 0 groups", Box::new(|l, n| counted(l, n, EMPTY))),
            ("6 roots, direct, 1 group", Box::new(|l, n| (roots(l, n, 6), l.DispatchMesh(1, 1, 1)).1)),
            ("6 roots, indirect, 1 group", Box::new(|l, n| (roots(l, n, 6), own(l, n, 0)).1)),
            ("6 roots, indirect, 0 groups", Box::new(|l, n| (roots(l, n, 6), own(l, n, EMPTY)).1)),
            ("6 roots, counted, 0 groups", Box::new(|l, n| (roots(l, n, 6), counted(l, n, EMPTY)).1)),
            ("pipeline, direct, 1 group", Box::new(|l, n| (change(l, n), l.DispatchMesh(1, 1, 1)).1)),
            ("pipeline, indirect, 1 group", Box::new(|l, n| (change(l, n), own(l, n, 0)).1)),
            ("pipeline, indirect, 0 groups", Box::new(|l, n| (change(l, n), own(l, n, EMPTY)).1)),
            ("pipeline, 6 roots, indirect, 1", Box::new(|l, n| (change(l, n), roots(l, n, 6), own(l, n, 0)).2)),
            ("pipeline, 6 roots, indirect, 0", Box::new(|l, n| (change(l, n), roots(l, n, 6), own(l, n, EMPTY)).2)),
            ("pipeline, 6 roots, direct, 1", Box::new(|l, n| (change(l, n), roots(l, n, 6), l.DispatchMesh(1, 1, 1)).2)),
            ("every 4th pipeline, 6 roots, indirect, 1", Box::new(|l, n| (change(l, n / 4), roots(l, n, 6), own(l, n, 0)).2)),
            ("every 4th pipeline, 6 roots, direct, 1", Box::new(|l, n| (change(l, n / 4), roots(l, n, 6), l.DispatchMesh(1, 1, 1)).2)),
            ("8 in one indirect, 1 group (per draw)", Box::new(|l, n| if n % 8 == 0 { l.ExecuteIndirect(&indirect, 8, &numbers, u64::from(n) * 12, None, 0) })),
            ("AS reads the number, 1 group", Box::new(|l, n| (if n == 0 { l.SetPipelineState(&amplified[0]) }, l.SetGraphicsRootShaderResourceView(ROOTS, here + u64::from(n) * 12), l.DispatchMesh(1, 1, 1)).2)),
            ("AS reads the number, 0 groups", Box::new(|l, n| (if n == 0 { l.SetPipelineState(&amplified[0]) }, l.SetGraphicsRootShaderResourceView(ROOTS, here + EMPTY + u64::from(n) * 12), l.DispatchMesh(1, 1, 1)).2)),
            ("AS, pipeline, 6 roots, 1 group", Box::new(|l, n| (l.SetPipelineState(&amplified[n as usize % PIPELINES]), roots(l, n, 6), l.SetGraphicsRootShaderResourceView(ROOTS, here + u64::from(n) * 12), l.DispatchMesh(1, 1, 1)).3)),
            ("AS, pipeline, 6 roots, 0 groups", Box::new(|l, n| (l.SetPipelineState(&amplified[n as usize % PIPELINES]), roots(l, n, 6), l.SetGraphicsRootShaderResourceView(ROOTS, here + EMPTY + u64::from(n) * 12), l.DispatchMesh(1, 1, 1)).3)),
            ("indirect, 1 group, numbers in upload memory", Box::new(|l, n| l.ExecuteIndirect(&indirect, 1, &near, u64::from(n) * 12, None, 0))),
            ("indirect, 1 group, 16 bytes apart", Box::new(|l, n| l.ExecuteIndirect(&strided[0], 1, &numbers, u64::from(n) * 12, None, 0))),
            ("indirect, 1 group, 32 bytes apart", Box::new(|l, n| l.ExecuteIndirect(&strided[1], 1, &numbers, u64::from(n) * 12, None, 0))),
            ("indirect, 1 group, 256 bytes apart", Box::new(|l, n| l.ExecuteIndirect(&strided[2], 1, &numbers, u64::from(n) * 12, None, 0))),
            ("indirect, always the same numbers", Box::new(|l, _| l.ExecuteIndirect(&indirect, 1, &numbers, 0, None, 0))),
            ("2 in one indirect (per draw)", Box::new(|l, n| if n % 2 == 0 { l.ExecuteIndirect(&indirect, 2, &numbers, u64::from(n) * 12, None, 0) })),
            ("64 in one indirect (per draw)", Box::new(|l, n| if n % 64 == 0 { l.ExecuteIndirect(&indirect, 64.min(EACH - n), &numbers, u64::from(n) * 12, None, 0) })),
            ("direct and indirect in turn", Box::new(|l, n| if n % 2 == 0 { l.DispatchMesh(1, 1, 1) } else { own(l, n, 0) })),
            ("asked first, yes, 1 group", Box::new(|l, n| (l.SetPredication(&whether, u64::from(n) * 8, D3D12_PREDICATION_OP_EQUAL_ZERO), own(l, n, 0)).1)),
            ("asked first, no", Box::new(|l, n| (l.SetPredication(&whether, NO + u64::from(n) * 8, D3D12_PREDICATION_OP_EQUAL_ZERO), own(l, n, EMPTY)).1)),
            ("asked once for all, yes", Box::new(|l, n| (if n == 0 { l.SetPredication(&whether, 0, D3D12_PREDICATION_OP_EQUAL_ZERO) }, own(l, n, 0)).1)),
            ("asked once for all, no", Box::new(|l, n| (if n == 0 { l.SetPredication(&whether, NO, D3D12_PREDICATION_OP_EQUAL_ZERO) }, own(l, n, EMPTY)).1)),
            ("asked for every 4, no", Box::new(|l, n| (if n % 4 == 0 { l.SetPredication(&whether, NO + u64::from(n) * 8, D3D12_PREDICATION_OP_EQUAL_ZERO) }, own(l, n, EMPTY)).1)),
            ("6 roots, asked first, no", Box::new(|l, n| (roots(l, n, 6), l.SetPredication(&whether, NO + u64::from(n) * 8, D3D12_PREDICATION_OP_EQUAL_ZERO), own(l, n, EMPTY)).2)),
            ("pipeline, 6 roots, asked first, no", Box::new(|l, n| (change(l, n), roots(l, n, 6), l.SetPredication(&whether, NO + u64::from(n) * 8, D3D12_PREDICATION_OP_EQUAL_ZERO), own(l, n, EMPTY)).3)),
            ("dispatch, direct", Box::new(|l, n| (if n == 0 { l.SetPipelineState(&little) }, l.Dispatch(1, 1, 1)).1)),
            ("dispatch, indirect, 1 group", Box::new(|l, n| (if n == 0 { l.SetPipelineState(&little) }, l.ExecuteIndirect(&dispatch, 1, &numbers, u64::from(n) * 12, None, 0)).1)),
            ("dispatch, indirect, 0 groups", Box::new(|l, n| (if n == 0 { l.SetPipelineState(&little) }, l.ExecuteIndirect(&dispatch, 1, &numbers, EMPTY + u64::from(n) * 12, None, 0)).1)),
            ("vertices, direct", Box::new(|l, n| (if n == 0 { l.SetPipelineState(&plain); l.IASetPrimitiveTopology(windows::Win32::Graphics::Direct3D::D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST) }, l.DrawInstanced(3, 1, 0, 0)).1)),
            ("vertices, indirect", Box::new(|l, n| (if n == 0 { l.SetPipelineState(&plain); l.IASetPrimitiveTopology(windows::Win32::Graphics::Direct3D::D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST) }, l.ExecuteIndirect(&draw, 1, &numbers, u64::from(n) * 16 % 60000, None, 0)).1)),
            ("20 roots + 1 group, one call each", Box::new(|l, n| l.ExecuteIndirect(&whole, 1, &whole_1, u64::from(n) * 176, None, 0))),
            ("20 roots + 1 group, 8 a call", Box::new(|l, n| if n % 8 == 0 { l.ExecuteIndirect(&whole, 8, &whole_1, u64::from(n) * 176, None, 0) })),
            ("20 roots + 1 group, all in one call", Box::new(|l, n| if n == 0 { l.ExecuteIndirect(&whole, EACH, &whole_1, 0, None, 0) })),
            ("20 roots + 0 groups, all in one call", Box::new(|l, n| if n == 0 { l.ExecuteIndirect(&whole, EACH, &whole_0, 0, None, 0) })),
            ("6 roots + 1 group, one call each", Box::new(|l, n| l.ExecuteIndirect(&some, 1, &some_1, u64::from(n) * 64, None, 0))),
            ("6 roots + 1 group, 3 a call", Box::new(|l, n| if n % 3 == 0 { l.ExecuteIndirect(&some, 3.min(EACH - n), &some_1, u64::from(n) * 64, None, 0) })),
            ("6 roots + 1 group, 8 a call", Box::new(|l, n| if n % 8 == 0 { l.ExecuteIndirect(&some, 8, &some_1, u64::from(n) * 64, None, 0) })),
            ("6 roots + 0 groups, 8 a call", Box::new(|l, n| if n % 8 == 0 { l.ExecuteIndirect(&some, 8, &some_0, u64::from(n) * 64, None, 0) })),
            ("8 in one indirect, 0 groups (per draw)", Box::new(|l, n| if n % 8 == 0 { l.ExecuteIndirect(&indirect, 8, &numbers, EMPTY + u64::from(n) * 12, None, 0) })),
        ];
        let mut least = vec![f64::MAX; ways.len()];
        // (`HUSTLER_DRAWS_NOT=<words>,…`: ways with these in their names are left out. The card did not come back from one, 12/27/2026.)
        // (Unless it is said otherwise: amplification shaders and calls that set root arguments hang an RX 6800 for good.)
        let not = std::env::var("HUSTLER_DRAWS_NOT").unwrap_or_else(|_| "AS reads,AS,roots +".into());
        let out = |name: &str| not.split(',').any(|n| !n.is_empty() && name.contains(n));
        for round in 0..8 {
            for (w, (name, way)) in ways.iter().enumerate().filter(|(_, (name, _))| !out(name)) {
                if round == 0 {
                    println!("try {name}");
                }
                let record = |l: &L| {
                    l.SetGraphicsRootSignature(&root);
                    l.SetComputeRootSignature(&root);
                    l.OMSetRenderTargets(1, Some(&onto), false, None);
                    l.RSSetViewports(&[D3D12_VIEWPORT { Width: 1920.0, Height: 1080.0, MaxDepth: 1.0, ..Default::default() }]);
                    l.RSSetScissorRects(&[windows::Win32::Foundation::RECT { left: 0, top: 0, right: 1920, bottom: 1080 }]);
                    l.SetPipelineState(&pipelines[0]);
                    roots(l, 0, ROOTS);
                    l.SetGraphicsRootShaderResourceView(ROOTS, here);
                    l.EndQuery(&queries, D3D12_QUERY_TYPE_TIMESTAMP, 0);
                    (0..EACH).for_each(|n| way(l, n));
                    l.SetPredication(None, 0, D3D12_PREDICATION_OP_EQUAL_ZERO);
                    l.EndQuery(&queries, D3D12_QUERY_TYPE_TIMESTAMP, 1);
                    l.ResolveQueryData(&queries, D3D12_QUERY_TYPE_TIMESTAMP, 0, 2, &times, 0);
                };
                // (`HUSTLER_DRAWS_RECORD=1`: recorded, never run: for the debug layer alone.)
                if std::env::var("HUSTLER_DRAWS_RECORD").is_ok() {
                    let a: ID3D12CommandAllocator = d.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT).unwrap();
                    let l: ID3D12GraphicsCommandList = d.CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_DIRECT, &a, None).unwrap();
                    record(&l.cast().unwrap());
                    let closed = l.Close();
                    let mut said = gpu.complaints();
                    said.dedup();
                    println!("  {closed:?} {:?}", said.iter().take(4).collect::<Vec<_>>());
                    continue;
                }
                gpu.run(record);
                let t: Vec<u64> = gpu.read_buffer(&times, 0, 16).chunks(8).map(|b| u64::from_le_bytes(b.try_into().unwrap())).collect();
                least[w] = least[w].min((t[1] - t[0]) as f64 / rate * 1e9 / f64::from(EACH));
            }
        }
        for ((name, _), ns) in ways.iter().zip(least) {
            println!("{name:42} {ns:7.0} ns a draw");
        }
        println!("{:?}", gpu.complaints());
    }
}

fn committed_target(d: &ID3D12Device) -> ID3D12Resource {
    let desc = D3D12_RESOURCE_DESC {
        Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
        Width: 1920,
        Height: 1080,
        DepthOrArraySize: 1,
        MipLevels: 1,
        Format: DXGI_FORMAT_R8G8B8A8_UNORM,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Flags: D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET,
        ..Default::default()
    };
    let mut r: Option<ID3D12Resource> = None;
    let heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() };
    // SAFETY: a plain creation.
    unsafe { d.CreateCommittedResource(&heap, D3D12_HEAP_FLAG_NONE, &desc, D3D12_RESOURCE_STATE_RENDER_TARGET, None, &mut r) }.unwrap();
    r.unwrap()
}
