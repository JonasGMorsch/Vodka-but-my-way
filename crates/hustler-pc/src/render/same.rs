//! Two forms of a compute program on the card, with the same memory: do they write the same? A tool for programs that were written anew by a script
//! (`scripts/improve/direct/fewer_threads.py`). The scenes are made up by an interpreter that ran both forms (`dxil_run.py` with `MEM=<file>`): only
//! what a program reads there is anything but nought, so that it does find something to do.
use std::collections::BTreeMap;

use windows::Win32::Graphics::Direct3D::ID3DBlob;
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;

use super::testgpu::{Gpu, committed};

/// Bytes of each buffer.
const EACH: u64 = 64 << 10;
/// Entries of the heap that programs find by a number, and those of a table behind them.
const BY_NUMBER: u32 = 4096;
const TABLE: u32 = 32;

/// What a program is told by a layout (class as DXIL counts them: 0 read, 1 written, 2 constants; space, slot) or finds by a number, and the kind of view.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Place {
    Bound(u32, u32, u32),
    Numbered(u32),
}

struct Scene {
    seed: u32,
    buffers: Vec<(Place, u32, Vec<(u32, u32)>)>,
}

fn scenes(file: &[u8]) -> Vec<Scene> {
    let words: Vec<u32> = file.as_chunks::<4>().0.iter().map(|w| u32::from_le_bytes(*w)).collect();
    let (mut at, mut all) = (0, Vec::new());
    while at < words.len() {
        assert_eq!(words[at], 0x454E_4353);
        let (seed, n) = (words[at + 1], words[at + 2]);
        at += 4;
        let mut buffers = Vec::new();
        for _ in 0..n {
            let [bound, class, space, slot, kind, count] = words[at..at + 6] else { unreachable!() };
            at += 6;
            let content = words[at..at + 2 * count as usize].as_chunks::<2>().0.iter().map(|&[a, v]| (a, v)).collect();
            at += 2 * count as usize;
            buffers.push((if bound == 1 { Place::Bound(class, space, slot) } else { Place::Numbered(slot) }, kind, content));
        }
        all.push(Scene { seed, buffers });
    }
    all
}

fn signature(device: &ID3D12Device, table: &[(u32, u32, u32)]) -> ID3D12RootSignature {
    let ranges: Vec<_> = table
        .iter()
        .map(|&(class, space, slot)| D3D12_DESCRIPTOR_RANGE {
            RangeType: [D3D12_DESCRIPTOR_RANGE_TYPE_SRV, D3D12_DESCRIPTOR_RANGE_TYPE_UAV, D3D12_DESCRIPTOR_RANGE_TYPE_CBV][class as usize],
            NumDescriptors: 1,
            BaseShaderRegister: slot,
            RegisterSpace: space,
            OffsetInDescriptorsFromTableStart: D3D12_DESCRIPTOR_RANGE_OFFSET_APPEND,
        })
        .collect();
    let parameter = D3D12_ROOT_PARAMETER {
        ParameterType: D3D12_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE,
        Anonymous: D3D12_ROOT_PARAMETER_0 { DescriptorTable: D3D12_ROOT_DESCRIPTOR_TABLE { NumDescriptorRanges: ranges.len() as u32, pDescriptorRanges: ranges.as_ptr() } },
        ShaderVisibility: D3D12_SHADER_VISIBILITY_ALL,
    };
    let desc = D3D12_ROOT_SIGNATURE_DESC {
        NumParameters: 1,
        pParameters: &parameter,
        Flags: D3D12_ROOT_SIGNATURE_FLAG_CBV_SRV_UAV_HEAP_DIRECTLY_INDEXED | D3D12_ROOT_SIGNATURE_FLAG_SAMPLER_HEAP_DIRECTLY_INDEXED,
        ..Default::default()
    };
    // SAFETY: plain creations of what lives until they are over.
    unsafe {
        let mut blob: Option<ID3DBlob> = None;
        D3D12SerializeRootSignature(&desc, D3D_ROOT_SIGNATURE_VERSION_1, &mut blob, None).expect("a signature");
        let blob = blob.expect("a signature");
        device.CreateRootSignature(0, std::slice::from_raw_parts(blob.GetBufferPointer().cast::<u8>(), blob.GetBufferSize())).expect("a signature")
    }
}

/// A view of one of a buffer's parts.
///
/// # Safety
/// `to` is an entry of a heap for views.
unsafe fn view(device: &ID3D12Device, buffer: &ID3D12Resource, part: u64, kind: u32, to: D3D12_CPU_DESCRIPTOR_HANDLE) {
    let (written, kind) = (kind & 0x1000 != 0, kind & 0xFF);
    let (format, each) = if kind == 10 { (DXGI_FORMAT_R32G32B32A32_FLOAT, 16) } else { (DXGI_FORMAT_R32_TYPELESS, 4) };
    let (first, count) = (part * EACH / each, (EACH / each) as u32);
    // SAFETY: the caller's word.
    unsafe {
        if kind == 13 {
            let desc = D3D12_CONSTANT_BUFFER_VIEW_DESC { BufferLocation: buffer.GetGPUVirtualAddress() + part * EACH, SizeInBytes: EACH as u32 };
            device.CreateConstantBufferView(Some(&desc), to);
        } else if written {
            let flags = if kind == 10 { D3D12_BUFFER_UAV_FLAG_NONE } else { D3D12_BUFFER_UAV_FLAG_RAW };
            let desc = D3D12_UNORDERED_ACCESS_VIEW_DESC {
                Format: format,
                ViewDimension: D3D12_UAV_DIMENSION_BUFFER,
                Anonymous: D3D12_UNORDERED_ACCESS_VIEW_DESC_0 { Buffer: D3D12_BUFFER_UAV { FirstElement: first, NumElements: count, Flags: flags, ..Default::default() } },
            };
            device.CreateUnorderedAccessView(buffer, None, Some(&desc), to);
        } else {
            let flags = if kind == 10 { D3D12_BUFFER_SRV_FLAG_NONE } else { D3D12_BUFFER_SRV_FLAG_RAW };
            let desc = D3D12_SHADER_RESOURCE_VIEW_DESC {
                Format: format,
                ViewDimension: D3D12_SRV_DIMENSION_BUFFER,
                Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
                Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 { Buffer: D3D12_BUFFER_SRV { FirstElement: first, NumElements: count, StructureByteStride: 0, Flags: flags } },
            };
            device.CreateShaderResourceView(buffer, Some(&desc), to);
        }
    }
}

/// `HUSTLER_SAME=<a.dxil>;<b.dxil>;<scenes>;<bindings>`: both write the same words in every scene. The bindings: numbers of 32 bits, four for each (class,
/// space, slot, kind). With `;loose` behind it the places may differ and only the words count (a program that takes its places from a counter).
#[test]
#[ignore = "needs the card, two forms of a program and scenes (HUSTLER_SAME)"]
fn both_forms_write_the_same() {
    let said = std::env::var("HUSTLER_SAME").expect("HUSTLER_SAME");
    let parts: Vec<&str> = said.split(';').collect();
    let read = |i: usize| std::fs::read(parts[i]).unwrap_or_else(|e| panic!("{}: {e}", parts[i]));
    let (programs, scenes, loose) = ([read(0), read(1)], scenes(&read(2)), parts.get(4) == Some(&"loose"));
    let bindings: Vec<[u32; 4]> = read(3).as_chunks::<16>().0.iter().map(|b| std::array::from_fn(|i| u32::from_le_bytes(b[4 * i..4 * i + 4].try_into().unwrap()))).collect();
    let table: Vec<_> = bindings.iter().map(|&[class, space, slot, _]| (class, space, slot)).collect();
    assert!(table.len() <= TABLE as usize);
    // (`HUSTLER_SAME_ONLY=0` or `1`: the first or the second form alone, twice: which one is it that stops the card?)
    let only: Option<usize> = std::env::var("HUSTLER_SAME_ONLY").ok().and_then(|v| v.trim().parse().ok()).filter(|&form| form < 2);
    let Some(gpu) = Gpu::get() else { return };
    let device = &gpu.device;
    let signature = signature(device, &table);
    let pipelines = programs.each_ref().map(|code| {
        let desc = D3D12_COMPUTE_PIPELINE_STATE_DESC {
            // SAFETY: borrowed for the call: the signature outlives it, and nothing drops this copy.
            pRootSignature: unsafe { std::mem::transmute_copy(&signature) },
            CS: D3D12_SHADER_BYTECODE { pShaderBytecode: code.as_ptr().cast(), BytecodeLength: code.len() },
            ..Default::default()
        };
        // SAFETY: a plain creation.
        unsafe { device.CreateComputePipelineState::<ID3D12PipelineState>(&desc) }.expect("a pipeline")
    });
    let desc = D3D12_DESCRIPTOR_HEAP_DESC { Type: D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV, NumDescriptors: BY_NUMBER + TABLE, Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE, NodeMask: 0 };
    let samplers = D3D12_DESCRIPTOR_HEAP_DESC { Type: D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER, NumDescriptors: 1, ..desc };
    // SAFETY: plain creations.
    let (heap, samplers): (ID3D12DescriptorHeap, ID3D12DescriptorHeap) = unsafe { (device.CreateDescriptorHeap(&desc).expect("a heap"), device.CreateDescriptorHeap(&samplers).expect("a heap")) };
    // SAFETY: plain questions.
    let (step, cpu, card) = unsafe {
        (device.GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV) as usize, heap.GetCPUDescriptorHandleForHeapStart(), heap.GetGPUDescriptorHandleForHeapStart())
    };
    let entry = |i: u32| D3D12_CPU_DESCRIPTOR_HANDLE { ptr: cpu.ptr + i as usize * step };
    let (mut wrote, mut other) = (0, Vec::new());
    for scene in &scenes {
        // (The first part of each stays nought, for all that nobody named.)
        let mut all: BTreeMap<Place, (u32, &[(u32, u32)])> = table.iter().zip(&bindings).map(|(&(c, s, r), b)| (Place::Bound(c, s, r), (b[3], &[][..]))).collect();
        all.extend(scene.buffers.iter().map(|(place, kind, content)| (*place, (*kind, &content[..]))));
        let mut had = [vec![0u8; EACH as usize], vec![0u8; EACH as usize]];
        let views: Vec<(Place, u32, usize, u64)> = all
            .iter()
            .map(|(&place, &(kind, content))| {
                let to = &mut had[usize::from(kind & 0x1000 != 0)];
                let part = to.len() as u64 / EACH;
                to.resize(to.len() + EACH as usize, 0);
                for &(at, v) in content {
                    to[(part * EACH) as usize + at as usize..][..4].copy_from_slice(&v.to_le_bytes());
                }
                (place, kind, usize::from(kind & 0x1000 != 0), part)
            })
            .collect();
        let reads = committed(device, D3D12_HEAP_TYPE_DEFAULT, had[0].len() as u64, D3D12_RESOURCE_FLAG_NONE);
        gpu.write_buffer(&reads, 0, &had[0]);
        let changed = [0, 1].map(|form| {
            let pipeline = &pipelines[only.unwrap_or(form)];
            eprintln!("scene {} of form {}", scene.seed, only.unwrap_or(form));
            let writes = committed(device, D3D12_HEAP_TYPE_DEFAULT, had[1].len() as u64, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS);
            gpu.write_buffer(&writes, 0, &had[1]);
            // SAFETY: entries of the heap, and buffers that live until the work is over.
            unsafe {
                (0..BY_NUMBER).for_each(|i| view(device, &reads, 0, 11, entry(i)));
                for &(place, kind, which, part) in &views {
                    let i = match place {
                        Place::Numbered(i) => i,
                        Place::Bound(c, s, r) => BY_NUMBER + table.iter().position(|t| *t == (c, s, r)).expect("a binding of the program's") as u32,
                    };
                    view(device, if which == 0 { &reads } else { &writes }, part, kind, entry(i));
                }
                gpu.run(|l| {
                    l.SetDescriptorHeaps(&[Some(heap.clone()), Some(samplers.clone())]);
                    l.SetComputeRootSignature(&signature);
                    l.SetPipelineState(pipeline);
                    l.SetComputeRootDescriptorTable(0, D3D12_GPU_DESCRIPTOR_HANDLE { ptr: card.ptr + u64::from(BY_NUMBER) * step as u64 });
                    l.Dispatch(1, 1, 1);
                });
            }
            let now = gpu.read_buffer(&writes, 0, had[1].len() as u64);
            let word = |of: &[u8], i: usize| u32::from_le_bytes(of[i..i + 4].try_into().unwrap());
            let mut changed: Vec<(usize, u32)> = (0..now.len()).step_by(4).filter(|&i| word(&now, i) != word(&had[1], i)).map(|i| (if loose { 0 } else { i }, word(&now, i))).collect();
            changed.sort_unstable();
            changed
        });
        wrote += usize::from(!changed[0].is_empty());
        if changed[0] != changed[1] {
            other.push(scene.seed);
            println!("scene {}: {:x?} against {:x?}", scene.seed, &changed[0][..changed[0].len().min(8)], &changed[1][..changed[1].len().min(8)]);
        }
    }
    println!("{} scenes, something written in {wrote}; different: {other:?}", scenes.len());
    assert!(!scenes.is_empty() && other.is_empty());
}
