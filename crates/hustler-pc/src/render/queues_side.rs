//! Which queues for compute the card works on at the same time (a measurement for people, not a test of anything). Windows gives a card's packets to its
//! engines, and two queues on one engine take turns, whatever is free on the card. Which engine a queue gets is the driver's choice.
use std::mem::ManuallyDrop;

use windows::Win32::Graphics::Direct3D12::*;
use windows::core::Interface;

use super::pipelines::tests::compiled;
use super::testgpu::{Gpu, committed};

/// One group that is busy for some milliseconds and fills nothing.
const BUSY: &str = "RWByteAddressBuffer o : register(u0); cbuffer C : register(b0) { uint turns; };
    [RootSignature(\"RootConstants(num32BitConstants=1, b0), UAV(u0)\")] [numthreads(64, 1, 1)] void main(uint3 t : SV_DispatchThreadID) {
        float x = t.x; for (uint i = 0; i < turns; i++) x = sin(x) * 1.0001 + 0.5; o.Store(t.x * 4, asuint(x)); }";
const TURNS: u32 = 400_000;

struct Lane {
    queue: ID3D12CommandQueue,
    list: ID3D12GraphicsCommandList,
    _room: ID3D12CommandAllocator,
}

#[test]
#[ignore = "a measurement"]
fn which_compute_queues_run_side_by_side() {
    let (Some(gpu), Some(code)) = (Gpu::get(), compiled("cs_6_6", BUSY)) else { return };
    let d = &gpu.device;
    let normal = D3D12_COMMAND_QUEUE_PRIORITY_NORMAL.0;
    let high = D3D12_COMMAND_QUEUE_PRIORITY_HIGH.0;
    let compute = D3D12_COMMAND_LIST_TYPE_COMPUTE;
    let mut kinds: Vec<(String, D3D12_COMMAND_LIST_TYPE, i32)> = vec![("draw".into(), D3D12_COMMAND_LIST_TYPE_DIRECT, normal)];
    kinds.extend((0..6).map(|n| (format!("c{n}"), compute, normal)));
    kinds.extend((0..3).map(|n| (format!("h{n}"), compute, high)));
    // SAFETY (the whole test): objects of ours that live until the card is done with them.
    unsafe {
        let signature: ID3D12RootSignature = d.CreateRootSignature(0, &code).expect("a signature");
        let desc = D3D12_COMPUTE_PIPELINE_STATE_DESC {
            pRootSignature: ManuallyDrop::new(Some(signature.clone())),
            CS: D3D12_SHADER_BYTECODE { pShaderBytecode: code.as_ptr().cast(), BytecodeLength: code.len() },
            ..Default::default()
        };
        let state: ID3D12PipelineState = d.CreateComputePipelineState(&desc).expect("a pipeline");
        let out = committed(d, D3D12_HEAP_TYPE_DEFAULT, 65536, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS);
        let lanes: Vec<Lane> = (0u32..)
            .zip(&kinds)
            .map(|(n, (_, kind, priority))| {
                let queue = d.CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC { Type: *kind, Priority: *priority, ..Default::default() }).expect("a queue");
                let room: ID3D12CommandAllocator = d.CreateCommandAllocator(*kind).unwrap();
                let l: ID3D12GraphicsCommandList = d.CreateCommandList(0, *kind, &room, &state).unwrap();
                l.SetComputeRootSignature(&signature);
                l.SetComputeRoot32BitConstant(0, TURNS, 0);
                l.SetComputeRootUnorderedAccessView(1, out.GetGPUVirtualAddress() + u64::from(n) * 1024);
                l.Dispatch(1, 1, 1);
                l.Close().unwrap();
                Lane { queue, list: l, _room: room }
            })
            .collect();
        let gate: ID3D12Fence = d.CreateFence(0, D3D12_FENCE_FLAG_NONE).unwrap();
        let ends: Vec<ID3D12Fence> = lanes.iter().map(|_| d.CreateFence(0, D3D12_FENCE_FLAG_NONE).unwrap()).collect();
        let mut turn = 0u64;
        // The time from the gate's opening until all of these are done.
        let mut run = |these: &[usize]| -> f64 {
            turn += 1;
            for &n in these {
                let lane = &lanes[n];
                lane.queue.Wait(&gate, turn).unwrap();
                lane.queue.ExecuteCommandLists(&[Some(lane.list.cast().unwrap())]);
                lane.queue.Signal(&ends[n], turn).unwrap();
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
            let began = std::time::Instant::now();
            gate.Signal(turn).unwrap();
            while these.iter().any(|&n| ends[n].GetCompletedValue() < turn) {
                std::hint::spin_loop();
            }
            began.elapsed().as_secs_f64() * 1e3
        };
        let mut middle = |these: &[usize]| {
            let mut all: Vec<f64> = (0..5).map(|_| run(these)).collect();
            all.sort_by(f64::total_cmp);
            all[2]
        };
        middle(&[0]);
        let alone: Vec<f64> = (0..lanes.len()).map(|n| middle(&[n])).collect();
        println!("alone, ms: {}", kinds.iter().zip(&alone).map(|(k, ms)| format!("{} {ms:.1}", k.0)).collect::<Vec<_>>().join(", "));
        println!("two at once, as a share of one after the other (50: side by side, 100: in turns):");
        println!("{:>6}{}", "", kinds.iter().map(|k| format!("{:>6}", k.0)).collect::<String>());
        for a in 0..lanes.len() {
            let mut row = format!("{:>6}", kinds[a].0);
            for b in 0..lanes.len() {
                row += &if a == b { "     -".into() } else { format!("{:>6.0}", 100.0 * middle(&[a, b]) / (alone[a] + alone[b])) };
            }
            println!("{row}");
        }
        for (name, these) in [("normal compute queues", (1..7).collect::<Vec<_>>()), ("the same beside the drawing", vec![0, 1, 2, 3, 4, 5, 6]),
            ("high ones first, then normal", vec![7, 8, 9, 1, 2, 3, 4, 5, 6]), ("drawing, one high, then normal", vec![0, 7, 1, 2, 3, 4, 5, 6])]
        {
            let each: Vec<String> = (1..=these.len()).map(|k| format!("{:.1}", middle(&these[..k]))).collect();
            println!("{name}, 1 to {} at once, ms: {}", these.len(), each.join(" "));
        }
        d.GetDeviceRemovedReason().expect("the card is there");
    }
}
