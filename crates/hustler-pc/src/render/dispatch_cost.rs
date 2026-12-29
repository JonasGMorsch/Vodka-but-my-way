//! Times for people: what a dispatch with nothing to do costs the card (a measurement, not a test of anything). 12/29/2026: the light that rays bring is worked
//! out by some 260 programs, one for each kind of surface, 900 dispatches a frame with numbers the card writes; 700 of them have no groups.
use windows::Win32::Graphics::Direct3D12::*;
use windows::core::Interface;

use super::draws_cost::signature;
use super::pipelines::tests::compiled;
use super::testgpu::{Gpu, committed};

const EACH: u32 = 500;
const ROOTS: u32 = 20;
const PROGRAMS: usize = 100;
/// Where the numbers without groups begin, and where "no" is said.
const EMPTY: u64 = 64 << 10;
const NO: u64 = 32 << 10;

type L = ID3D12GraphicsCommandList7;

#[test]
#[ignore = "a measurement"]
fn what_an_empty_dispatch_costs() {
    let Some(gpu) = Gpu::get() else { return };
    let d = &gpu.device;
    let root = signature(d);
    let uses: String = (0..ROOTS).map(|n| format!("cbuffer C{n} : register(b{n}) {{ float4 c{n}[16]; }};\n")).collect();
    // (`HUSTLER_STEPS=<n>`: how long the programs are.)
    let length: usize = std::env::var("HUSTLER_STEPS").ok().and_then(|v| v.parse().ok()).unwrap_or(150);
    let sources: Vec<String> = (0..PROGRAMS)
        .map(|k| {
            let steps: String = (0..length).map(|s| format!("a = mad(a, c{}[(uint(a.x) + {s}) & 15], sin(a.yzwx + {}.0));\n", (s + k) % 20, s * 7 + k)).collect();
            format!("{uses} RWByteAddressBuffer o : register(u0); [numthreads(32, 1, 1)] void main(uint n : SV_DispatchThreadID) {{ float4 a = n; {steps} if (a.x == 1234.5) c0_out(a); }}")
                .replace("if (a.x == 1234.5) c0_out(a);", "if (a.x == 1234.5) InterlockedAdd(g, 1);")
                .replace("RWByteAddressBuffer o : register(u0);", "groupshared uint g;")
        })
        .collect();
    let codes: Vec<Option<Vec<u8>>> = std::thread::scope(|s| {
        let all: Vec<_> = sources.iter().map(|t| s.spawn(|| compiled("cs_6_5", t))).collect();
        all.into_iter().map(|t| t.join().unwrap()).collect()
    });
    // SAFETY: plain creations and lists of our own, run to their end.
    unsafe {
        let programs: Vec<ID3D12PipelineState> = codes
            .iter()
            .map(|c| {
                let c = c.as_ref().unwrap();
                let mut desc = D3D12_COMPUTE_PIPELINE_STATE_DESC {
                    pRootSignature: std::mem::ManuallyDrop::new(Some(root.clone())),
                    CS: D3D12_SHADER_BYTECODE { pShaderBytecode: c.as_ptr().cast(), BytecodeLength: c.len() },
                    ..Default::default()
                };
                let p = d.CreateComputePipelineState(&desc).unwrap();
                std::mem::ManuallyDrop::drop(&mut desc.pRootSignature);
                p
            })
            .collect();
        let argument = D3D12_INDIRECT_ARGUMENT_DESC { Type: D3D12_INDIRECT_ARGUMENT_TYPE_DISPATCH, ..Default::default() };
        let desc = D3D12_COMMAND_SIGNATURE_DESC { ByteStride: 32, NumArgumentDescs: 1, pArgumentDescs: &argument, NodeMask: 0 };
        let mut dispatch: Option<ID3D12CommandSignature> = None;
        d.CreateCommandSignature(&desc, None, &mut dispatch).unwrap();
        let dispatch = dispatch.unwrap();
        let numbers = committed(d, D3D12_HEAP_TYPE_DEFAULT, 256 << 10, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS);
        let of = |groups: u32| (0..EACH).flat_map(|_| [groups, 1, 1, 0, 0, 0, 0, 0]).flat_map(u32::to_le_bytes).collect::<Vec<u8>>();
        gpu.write_buffer(&numbers, 0, &of(1));
        gpu.write_buffer(&numbers, EMPTY, &of(0));
        let whether = committed(d, D3D12_HEAP_TYPE_DEFAULT, 64 << 10, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS);
        gpu.write_buffer(&whether, 0, &(0..EACH).flat_map(|_| 1u64.to_le_bytes()).collect::<Vec<u8>>());
        gpu.write_buffer(&whether, NO, &vec![0u8; 8 * EACH as usize]);
        let constants = committed(d, D3D12_HEAP_TYPE_DEFAULT, 2 << 20, D3D12_RESOURCE_FLAG_NONE);
        let va = constants.GetGPUVirtualAddress();
        let heap = |count| {
            let mut q: Option<ID3D12QueryHeap> = None;
            d.CreateQueryHeap(&D3D12_QUERY_HEAP_DESC { Type: D3D12_QUERY_HEAP_TYPE_TIMESTAMP, Count: count, NodeMask: 0 }, &mut q).unwrap();
            q.unwrap()
        };
        let (queries, marks) = (heap(2), heap(EACH));
        let times = committed(d, D3D12_HEAP_TYPE_DEFAULT, 16, D3D12_RESOURCE_FLAG_NONE);
        let rate = gpu.queue.GetTimestampFrequency().unwrap() as f64;
        let roots = |l: &L, n: u32, many: u32| (0..many).for_each(|p| l.SetComputeRootConstantBufferView(p, va + u64::from((n * 7 + p) % 4000) * 256));
        let program = |l: &L, n: u32| l.SetPipelineState(&programs[n as usize % PROGRAMS]);
        let run = |l: &L, n: u32, from: u64| l.ExecuteIndirect(&dispatch, 1, &numbers, from + u64::from(n) * 32, None, 0);
        let ask = |l: &L, n: u32, at: u64| l.SetPredication(&whether, at + u64::from(n) * 8, D3D12_PREDICATION_OP_EQUAL_ZERO);
        let mark = |l: &L, n: u32| l.EndQuery(&marks, D3D12_QUERY_TYPE_TIMESTAMP, n);
        // A program that works for a while, and lists of the other kinds.
        let long = compiled("cs_6_5", "RWByteAddressBuffer o : register(u0); groupshared uint g; [numthreads(64, 1, 1)] void main(uint n : SV_DispatchThreadID) { float4 a = n; [loop] for (uint k = 0; k < 600; ++k) a = sin(a.yzwx * 1.01 + k); if (a.x == 1234.5) InterlockedAdd(g, 1); }".replace("RWByteAddressBuffer o : register(u0); ", "").as_str()).unwrap();
        let mut desc = D3D12_COMPUTE_PIPELINE_STATE_DESC { pRootSignature: std::mem::ManuallyDrop::new(Some(root.clone())), CS: D3D12_SHADER_BYTECODE { pShaderBytecode: long.as_ptr().cast(), BytecodeLength: long.len() }, ..Default::default() };
        let long: ID3D12PipelineState = d.CreateComputePipelineState(&desc).unwrap();
        std::mem::ManuallyDrop::drop(&mut desc.pRootSignature);
        let work = |l: &L| (l.SetPipelineState(&long), l.Dispatch(30000, 1, 1)).1;
        let memory: ID3D12CommandAllocator = d.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_BUNDLE).unwrap();
        let bundle: ID3D12GraphicsCommandList7 = d.CreateCommandList::<_, _, ID3D12GraphicsCommandList>(0, D3D12_COMMAND_LIST_TYPE_BUNDLE, &memory, None).unwrap().cast().unwrap();
        bundle.SetComputeRootSignature(&root);
        (0..EACH).for_each(|n| (program(&bundle, n), roots(&bundle, n, 20), run(&bundle, n, EMPTY)).2);
        bundle.Close().unwrap();
        let ways: Vec<(&str, Box<dyn Fn(&L, u32)>)> = vec![
            ("long work alone", Box::new(|l, n| if n == 0 { work(l) })),
            ("long work, then programs, none", Box::new(|l, n| (if n == 0 { work(l) }, program(l, n), run(l, n, EMPTY)).2)),
            ("programs, none, then long work", Box::new(|l, n| (program(l, n), run(l, n, EMPTY), if n == EACH - 1 { work(l) }).2)),
            ("programs, none, in a bundle", Box::new(|l, n| if n == 0 { l.ExecuteBundle(&bundle) })),
            ("nothing", Box::new(|_, _| {})),
            ("marks alone", Box::new(|l, n| mark(l, n))),
            ("one program, none", Box::new(|l, n| run(l, n, EMPTY))),
            ("programs, none", Box::new(|l, n| (program(l, n), run(l, n, EMPTY)).1)),
            ("programs, 10 roots, none", Box::new(|l, n| (program(l, n), roots(l, n, 10), run(l, n, EMPTY)).2)),
            ("programs, 20 roots, none", Box::new(|l, n| (program(l, n), roots(l, n, 20), run(l, n, EMPTY)).2)),
            ("programs, 20 roots, none, marks", Box::new(|l, n| (mark(l, n), program(l, n), roots(l, n, 20), run(l, n, EMPTY)).3)),
            ("programs, 20 roots, direct none", Box::new(|l, n| (program(l, n), roots(l, n, 20), l.Dispatch(0, 1, 1)).2)),
            ("programs, 20 roots, one group", Box::new(|l, n| (program(l, n), roots(l, n, 20), run(l, n, 0)).2)),
            ("programs, 20 roots, asked each: no", Box::new(|l, n| (program(l, n), roots(l, n, 20), ask(l, n, NO), run(l, n, EMPTY)).3)),
            ("programs, 20 roots, asked once: no", Box::new(|l, n| (if n == 0 { ask(l, 0, NO) }, program(l, n), roots(l, n, 20), run(l, n, EMPTY)).3)),
            ("programs, 20 roots, asked once: yes", Box::new(|l, n| (if n == 0 { ask(l, 0, 0) }, program(l, n), roots(l, n, 20), run(l, n, EMPTY)).3)),
            ("programs, 20 roots, asked every 16: no", Box::new(|l, n| (if n % 16 == 0 { ask(l, n, NO) }, program(l, n), roots(l, n, 20), run(l, n, EMPTY)).3)),
            ("programs in turn, 2 only, none", Box::new(|l, n| (program(l, n % 2), run(l, n, EMPTY)).1)),
            ("programs in turn, 10 only, none", Box::new(|l, n| (program(l, n % 10), run(l, n, EMPTY)).1)),
            ("programs, 5 runs of each, none", Box::new(|l, n| (program(l, n / 5), run(l, n, EMPTY)).1)),
            ("programs, no dispatch", Box::new(|l, n| program(l, n))),
            ("20 roots, no dispatch", Box::new(|l, n| roots(l, n, 20))),
        ];
        let mut least = vec![f64::MAX; ways.len()];
        for _ in 0..6 {
            for (w, (_, way)) in ways.iter().enumerate() {
                gpu.run(|l| {
                    l.SetComputeRootSignature(&root);
                    program(l, 0);
                    roots(l, 0, ROOTS);
                    l.EndQuery(&queries, D3D12_QUERY_TYPE_TIMESTAMP, 0);
                    (0..EACH).for_each(|n| way(l, n));
                    l.SetPredication(None, 0, D3D12_PREDICATION_OP_EQUAL_ZERO);
                    l.EndQuery(&queries, D3D12_QUERY_TYPE_TIMESTAMP, 1);
                    l.ResolveQueryData(&queries, D3D12_QUERY_TYPE_TIMESTAMP, 0, 2, &times, 0);
                });
                let t: Vec<u64> = gpu.read_buffer(&times, 0, 16).chunks(8).map(|b| u64::from_le_bytes(b.try_into().unwrap())).collect();
                least[w] = least[w].min((t[1] - t[0]) as f64 / rate * 1e9 / f64::from(EACH));
            }
        }
        println!("{} bytes a program", codes[0].as_ref().unwrap().len());
        for ((name, _), ns) in ways.iter().zip(least) {
            println!("{name:42} {ns:7.0} ns each");
        }
        println!("{:?}", gpu.complaints());
    }
}
