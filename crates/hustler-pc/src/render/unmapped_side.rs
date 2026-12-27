//! What a card does where a program reads or writes a place of a reserved buffer that has no memory (a measurement for people: a card that stops there takes
//! the device with it, so one case a run: `HUSTLER_CASE`). Direct3D says noughts are read and writes are lost.
use std::mem::ManuallyDrop;
use std::time::Instant;

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;

use super::mapper::{Mapper, Row};
use super::pipelines::tests::compiled;
use super::space::{STEP, buffer_desc};
use super::testgpu::{Gpu, committed};

const TILE: u64 = 65536;
const SIZE: u64 = 1024 * TILE;

/// `HOW` 0: by a view in the heap; 1: by an address; 2: as constants by a view; 3: written by an address; 4: written by a view.
const SOURCE: &str = "
    ByteAddressBuffer by_address : register(t0); RWByteAddressBuffer o : register(u0); RWByteAddressBuffer to : register(u1);
    struct Rows { uint4 row[16]; };
    [RootSignature(\"RootFlags(CBV_SRV_UAV_HEAP_DIRECTLY_INDEXED), SRV(t0), UAV(u0), UAV(u1)\")] [numthreads(1, 1, 1)] void main() {
        uint got = 1;
        #if HOW == 0
        ByteAddressBuffer b = ResourceDescriptorHeap[0]; got = b.Load(0);
        #elif HOW == 1
        got = by_address.Load(0);
        #elif HOW == 2
        ConstantBuffer<Rows> c = ResourceDescriptorHeap[1]; got = c.row[1].y;
        #elif HOW == 3
        to.Store(0, 5); got = 0;
        #else
        RWByteAddressBuffer b = ResourceDescriptorHeap[2]; b.Store(0, 5); got = 0;
        #endif
        o.Store(0, got + 100); }";

/// What a program reads at byte `at` of a reserved buffer.
fn look(gpu: &Gpu, reserved: &ID3D12Resource, at: u64, how: u32) -> Option<u32> {
    let code = compiled("cs_6_6", &format!("#define HOW {how}\n{SOURCE}"))?;
    let d = &gpu.device;
    // SAFETY: objects of ours that live until the list has run.
    unsafe {
        let views: ID3D12DescriptorHeap = d
            .CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC {
                Type: D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,
                NumDescriptors: 3,
                Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                NodeMask: 0,
            })
            .unwrap();
        let step = d.GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV) as usize;
        let place = |n: usize| D3D12_CPU_DESCRIPTOR_HANDLE { ptr: views.GetCPUDescriptorHandleForHeapStart().ptr + n * step };
        let raw = D3D12_SHADER_RESOURCE_VIEW_DESC {
            Format: DXGI_FORMAT_R32_TYPELESS,
            ViewDimension: D3D12_SRV_DIMENSION_BUFFER,
            Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
            Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 {
                Buffer: D3D12_BUFFER_SRV { FirstElement: at / 4, NumElements: 16384, Flags: D3D12_BUFFER_SRV_FLAG_RAW, ..Default::default() },
            },
        };
        d.CreateShaderResourceView(reserved, Some(&raw), place(0));
        d.CreateConstantBufferView(Some(&D3D12_CONSTANT_BUFFER_VIEW_DESC { BufferLocation: reserved.GetGPUVirtualAddress() + at, SizeInBytes: 65536 }), place(1));
        let writes = D3D12_UNORDERED_ACCESS_VIEW_DESC {
            Format: DXGI_FORMAT_R32_TYPELESS,
            ViewDimension: D3D12_UAV_DIMENSION_BUFFER,
            Anonymous: D3D12_UNORDERED_ACCESS_VIEW_DESC_0 {
                Buffer: D3D12_BUFFER_UAV { FirstElement: at / 4, NumElements: 16384, Flags: D3D12_BUFFER_UAV_FLAG_RAW, ..Default::default() },
            },
        };
        d.CreateUnorderedAccessView(reserved, None, Some(&writes), place(2));
        let signature: ID3D12RootSignature = d.CreateRootSignature(0, &code).unwrap();
        let desc = D3D12_COMPUTE_PIPELINE_STATE_DESC {
            pRootSignature: ManuallyDrop::new(Some(signature.clone())),
            CS: D3D12_SHADER_BYTECODE { pShaderBytecode: code.as_ptr().cast(), BytecodeLength: code.len() },
            ..Default::default()
        };
        let state: ID3D12PipelineState = d.CreateComputePipelineState(&desc).unwrap();
        let out = committed(d, D3D12_HEAP_TYPE_DEFAULT, 256, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS);
        gpu.run(|l| {
            l.SetDescriptorHeaps(&[Some(views.clone())]);
            l.SetComputeRootSignature(&signature);
            l.SetPipelineState(&state);
            l.SetComputeRootShaderResourceView(0, reserved.GetGPUVirtualAddress() + at);
            l.SetComputeRootUnorderedAccessView(1, out.GetGPUVirtualAddress());
            l.SetComputeRootUnorderedAccessView(2, reserved.GetGPUVirtualAddress() + at);
            l.Dispatch(1, 1, 1);
        });
        Some(u32::from_le_bytes(gpu.read_buffer(&out, 0, 4).try_into().unwrap()).wrapping_sub(100))
    }
}

#[test]
#[ignore = "a measurement, and the card may stop"]
fn what_is_read_where_no_memory_is() {
    let Some(case) = std::env::var("HUSTLER_CASE").ok().and_then(|v| v.trim().parse::<u32>().ok()) else { return };
    // Tens: 0 never spoken of, 1 mapped to nothing, 2 mapped to memory and then to nothing, 3 to memory (the control).
    let (before, how) = (case / 10, case % 10);
    let Some(gpu) = Gpu::get() else { return };
    let d = &gpu.device;
    // SAFETY: objects of ours that live until the list has run.
    unsafe {
        let desc = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
            Width: SIZE,
            Height: 1,
            DepthOrArraySize: 1,
            MipLevels: 1,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
            Flags: D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,
            ..Default::default()
        };
        let mut reserved: Option<ID3D12Resource> = None;
        d.CreateReservedResource(&desc, D3D12_RESOURCE_STATE_COMMON, None, &mut reserved).unwrap();
        let reserved = reserved.unwrap();
        let heap: ID3D12Heap = {
            let mut h = None;
            let desc = D3D12_HEAP_DESC {
                SizeInBytes: 16 * TILE,
                Properties: D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() },
                Flags: D3D12_HEAP_FLAG_ALLOW_ONLY_BUFFERS,
                ..Default::default()
            };
            d.CreateHeap(&desc, &mut h).unwrap();
            h.unwrap()
        };
        let map = |tile: u32, memory: Option<u32>| {
            let at = D3D12_TILED_RESOURCE_COORDINATE { X: tile, ..Default::default() };
            let size = D3D12_TILE_REGION_SIZE { NumTiles: 1, ..Default::default() };
            let flags = if memory.is_some() { D3D12_TILE_RANGE_FLAG_NONE } else { D3D12_TILE_RANGE_FLAG_NULL };
            let (from, count) = (memory.unwrap_or(0), 1u32);
            let pool = memory.map(|_| &heap);
            gpu.queue.UpdateTileMappings(&reserved, 1, Some(&at), Some(&size), pool, 1, Some(&flags), Some(&from), Some(&count), D3D12_TILE_MAPPING_FLAG_NONE);
        };
        // (Some of it has memory, as a window of ours has.)
        map(500, Some(0));
        match before {
            1 => map(0, None),
            2 => {
                map(0, Some(1));
                map(0, None);
            }
            3 => map(0, Some(1)),
            _ => {}
        }
        println!("CASE {case:02}: the card goes on, read {:?}", look(&gpu, &reserved, 0, how));
    }
}

fn window(gpu: &Gpu, bytes: u64) -> ID3D12Resource {
    let mut made: Option<ID3D12Resource> = None;
    // SAFETY: a plain creation.
    unsafe { gpu.device.CreateReservedResource(&buffer_desc(bytes, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS), D3D12_RESOURCE_STATE_COMMON, None, &mut made) }.unwrap();
    made.unwrap()
}

/// Whatever the card does by itself where no memory is, the renderer's own buffers read as noughts there: before the first memory comes, beside it, and
/// when it has gone again.
#[test]
fn places_without_memory_read_as_noughts() {
    let _card_test = crate::d3d::tests::one_at_a_time();
    let Some(gpu) = Gpu::get() else { return };
    let mapper = Mapper::new(&gpu.device).expect("a mapper");
    let buffer = window(&gpu, SIZE);
    mapper.begins(&buffer, SIZE);
    let mut heap: Option<ID3D12Heap> = None;
    let desc = D3D12_HEAP_DESC {
        SizeInBytes: 2 * TILE,
        Properties: D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() },
        Flags: D3D12_HEAP_FLAG_ALLOW_ONLY_BUFFERS,
        ..Default::default()
    };
    // SAFETY: a plain creation.
    unsafe { gpu.device.CreateHeap(&desc, &mut heap) }.unwrap();
    mapper.map(&buffer, heap.as_ref(), &[Row { to: 5, from: 0, tiles: 2 }]);
    for at in [0, 5, 7, 1023] {
        for how in 0..3 {
            assert!(matches!(look(&gpu, &buffer, at * TILE, how), None | Some(0)), "tile {at}, {how}");
        }
    }
    mapper.map(&buffer, None, &[Row { to: 6, from: 0, tiles: 1 }]);
    mapper.settle();
    assert!(matches!(look(&gpu, &buffer, 6 * TILE, 1), None | Some(0)), "memory that went");
}

#[test]
#[ignore = "a measurement"]
fn what_the_ground_costs() {
    let Some(gpu) = Gpu::get() else { return };
    let used = || {
        // SAFETY: plain queries.
        unsafe {
            let card: IDXGIAdapter3 = CreateDXGIFactory1::<IDXGIFactory4>().unwrap().EnumAdapterByLuid(gpu.device.GetAdapterLuid()).unwrap();
            let mut said = DXGI_QUERY_VIDEO_MEMORY_INFO::default();
            card.QueryVideoMemoryInfo(0, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, &mut said).unwrap();
            said.CurrentUsage >> 20
        }
    };
    let mapper = Mapper::new(&gpu.device).expect("a mapper");
    let before = used();
    let mut all = Vec::new();
    for n in 1..=16 {
        let buffer = window(&gpu, 2 * STEP);
        let began = Instant::now();
        mapper.begins(&buffer, 2 * STEP);
        mapper.settle();
        println!("window {n} of 4 GiB: {:.2} ms, {} MiB of the card in all", began.elapsed().as_secs_f64() * 1e3, used() - before);
        all.push(buffer);
    }
}

#[test]
#[ignore = "a measurement"]
fn what_a_larger_ground_costs() {
    let Some(gpu) = Gpu::get() else { return };
    let all = 2 * STEP / TILE;
    for (mib, flags) in [(2u64, D3D12_HEAP_FLAG_ALLOW_ONLY_BUFFERS), (16, D3D12_HEAP_FLAG_ALLOW_ONLY_BUFFERS), (64, D3D12_HEAP_FLAG_ALLOW_ONLY_BUFFERS), (256, D3D12_HEAP_FLAG_ALLOW_ONLY_BUFFERS)] {
        let desc = D3D12_HEAP_DESC {
            SizeInBytes: mib << 20,
            Properties: D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() },
            Flags: flags,
            ..Default::default()
        };
        let each = (mib << 20) / TILE;
        let n = (all / each) as usize;
        // SAFETY: objects of ours, which live until the queue has done what it was asked.
        unsafe {
            let mut heap: Option<ID3D12Heap> = None;
            gpu.device.CreateHeap(&desc, &mut heap).unwrap();
            let heap = heap.unwrap();
            let fence: ID3D12Fence = gpu.device.CreateFence(0, D3D12_FENCE_FLAG_NONE).unwrap();
            let buffer = window(&gpu, 2 * STEP);
            let mut time = |turn: u64, what: &str, tiles: u64, null: bool| {
                let n = (tiles / each).max(1) as usize;
                let one = tiles.min(each) as u32;
                let starts: Vec<_> = (0..n).map(|k| D3D12_TILED_RESOURCE_COORDINATE { X: k as u32 * one, ..Default::default() }).collect();
                let sizes = vec![D3D12_TILE_REGION_SIZE { NumTiles: one, ..Default::default() }; n];
                let (from, counts) = (vec![0u32; n], vec![one; n]);
                let nulls = vec![D3D12_TILE_RANGE_FLAG_NULL; n];
                let began = Instant::now();
                gpu.queue.UpdateTileMappings(
                    &buffer,
                    n as u32,
                    Some(starts.as_ptr()),
                    Some(sizes.as_ptr()),
                    (!null).then_some(&heap),
                    n as u32,
                    null.then_some(nulls.as_ptr()),
                    Some(from.as_ptr()),
                    Some(counts.as_ptr()),
                    D3D12_TILE_MAPPING_FLAG_NONE,
                );
                let asked = began.elapsed();
                gpu.queue.Signal(&fence, turn).unwrap();
                fence.SetEventOnCompletion(turn, Default::default()).unwrap();
                println!("{mib} MiB, {what}: asked {:.2} ms, done {:.2} ms", asked.as_secs_f64() * 1e3, began.elapsed().as_secs_f64() * 1e3);
            };
            time(1, "one tile", 1, false);
            time(2, "a whole window", all, false);
            time(3, "again", all, false);
            time(4, "one tile", 1, false);
            time(5, "to nothing", all, true);
            let _ = n;
        }
    }
}
