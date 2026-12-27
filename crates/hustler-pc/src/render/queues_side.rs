//! Which queues for compute the card works on at the same time (a measurement for people, not a test of anything). Windows gives a card's packets to its
//! engines, and two queues on one engine take turns, whatever is free on the card. Which engine a queue gets is the driver's choice.
use std::mem::ManuallyDrop;

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;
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
        let back = committed(d, D3D12_HEAP_TYPE_READBACK, 65536, D3D12_RESOURCE_FLAG_NONE);
        let mut times: Option<ID3D12QueryHeap> = None;
        let asks = D3D12_QUERY_HEAP_DESC { Type: D3D12_QUERY_HEAP_TYPE_TIMESTAMP, Count: 64, NodeMask: 0 };
        d.CreateQueryHeap(&asks, &mut times).expect("times");
        let times = times.unwrap();
        let lanes: Vec<Lane> = (0u32..)
            .zip(&kinds)
            .map(|(n, (_, kind, priority))| {
                let queue = d.CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC { Type: *kind, Priority: *priority, ..Default::default() }).expect("a queue");
                let room: ID3D12CommandAllocator = d.CreateCommandAllocator(*kind).unwrap();
                let l: ID3D12GraphicsCommandList = d.CreateCommandList(0, *kind, &room, &state).unwrap();
                l.SetComputeRootSignature(&signature);
                l.SetComputeRoot32BitConstant(0, TURNS, 0);
                l.SetComputeRootUnorderedAccessView(1, out.GetGPUVirtualAddress() + u64::from(n) * 1024);
                l.EndQuery(&times, D3D12_QUERY_TYPE_TIMESTAMP, n * 2);
                l.Dispatch(1, 1, 1);
                let done = D3D12_RESOURCE_BARRIER {
                    Type: D3D12_RESOURCE_BARRIER_TYPE_UAV,
                    Anonymous: D3D12_RESOURCE_BARRIER_0 { UAV: ManuallyDrop::new(D3D12_RESOURCE_UAV_BARRIER { pResource: ManuallyDrop::new(None) }) },
                    ..Default::default()
                };
                l.ResourceBarrier(&[done]);
                l.EndQuery(&times, D3D12_QUERY_TYPE_TIMESTAMP, n * 2 + 1);
                l.ResolveQueryData(&times, D3D12_QUERY_TYPE_TIMESTAMP, n * 2, 2, &back, u64::from(n) * 16);
                l.Close().unwrap();
                Lane { queue, list: l, _room: room }
            })
            .collect();
        let rate = lanes[0].queue.GetTimestampFrequency().unwrap() as f64;
        let gate: ID3D12Fence = d.CreateFence(0, D3D12_FENCE_FLAG_NONE).unwrap();
        let end: ID3D12Fence = d.CreateFence(0, D3D12_FENCE_FLAG_NONE).unwrap();
        let mut turn = 0u64;
        let mut run = |these: &[usize]| -> Vec<[f64; 2]> {
            turn += 1;
            for &n in these {
                let lane = &lanes[n];
                lane.queue.Wait(&gate, turn).unwrap();
                lane.queue.ExecuteCommandLists(&[Some(lane.list.cast().unwrap())]);
                lane.queue.Signal(&end, turn * 100 + n as u64).unwrap();
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
            gate.Signal(turn).unwrap();
            // (Each says its own number, in any order: all are waited for by a queue of their own.)
            for &n in these {
                let own: ID3D12Fence = d.CreateFence(0, D3D12_FENCE_FLAG_NONE).unwrap();
                lanes[n].queue.Signal(&own, 1).unwrap();
                own.SetEventOnCompletion(1, Default::default()).unwrap();
            }
            let mut p = std::ptr::null_mut();
            back.Map(0, None, Some(&mut p)).unwrap();
            let read = these.iter().map(|&n| [0, 1].map(|k| p.cast::<u64>().add(n * 2 + k).read() as f64 / rate * 1e3)).collect();
            back.Unmap(0, None);
            read
        };
        run(&[0]);
        let alone: Vec<f64> = (0..lanes.len()).map(|n| run(&[n])[0]).map(|[a, b]| b - a).collect();
        println!("alone, ms: {}", kinds.iter().zip(&alone).map(|(k, ms)| format!("{} {ms:.1}", k.0)).collect::<Vec<_>>().join(", "));
        println!("side by side, in % of the shorter one (0: one after the other):");
        println!("{:>6}{}", "", kinds.iter().map(|k| format!("{:>6}", k.0)).collect::<String>());
        for a in 0..lanes.len() {
            let mut row = format!("{:>6}", kinds[a].0);
            for b in 0..lanes.len() {
                if a == b {
                    row += "     -";
                    continue;
                }
                let mut shares: Vec<f64> = (0..3)
                    .map(|_| {
                        let t = run(&[a, b]);
                        let both = t[0][1].min(t[1][1]) - t[0][0].max(t[1][0]);
                        100.0 * both.max(0.0) / (t[0][1] - t[0][0]).min(t[1][1] - t[1][0])
                    })
                    .collect();
                shares.sort_by(f64::total_cmp);
                row += &format!("{:>6.0}", shares[1]);
            }
            println!("{row}");
        }
        d.GetDeviceRemovedReason().expect("the card is there");
    }
}
