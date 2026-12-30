//! A picture through AMD's library, on the card (`HUSTLER_FSR=<its folder>`; without it the tests pass by: nothing of AMD's comes with us).
use std::path::PathBuf;

use super::super::testgpu::Gpu;
use super::*;

const DRAWN: [u32; 2] = [640, 368];
const SHOWN: [u32; 2] = [960, 544];

fn texture(device: &ID3D12Device, [width, height]: [u32; 2], format: DXGI_FORMAT, flags: D3D12_RESOURCE_FLAGS) -> ID3D12Resource {
    let desc = D3D12_RESOURCE_DESC1 {
        Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
        Width: u64::from(width),
        Height: height,
        DepthOrArraySize: 1,
        MipLevels: 1,
        Format: format,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Flags: flags,
        ..Default::default()
    };
    let mut made: Option<ID3D12Resource> = None;
    let heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() };
    let device: ID3D12Device10 = device.cast().expect("a device of today");
    // SAFETY: a plain creation, at home as the renderer's are.
    unsafe { device.CreateCommittedResource3(&heap, D3D12_HEAP_FLAG_NONE, &desc, D3D12_BARRIER_LAYOUT_COMMON, None, None, None, &mut made) }.expect("a texture");
    made.expect("a texture")
}

/// Fills one with a value, from home and back.
fn fill(gpu: &Gpu, list: &ID3D12GraphicsCommandList7, texture: &ID3D12Resource, value: [f32; 4]) {
    // SAFETY: plain calls; the heap lives until the list has run ([`Gpu::run`] waits), kept below.
    unsafe {
        let heap: ID3D12DescriptorHeap = gpu
            .device
            .CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC { Type: D3D12_DESCRIPTOR_HEAP_TYPE_RTV, NumDescriptors: 1, ..Default::default() })
            .expect("a heap");
        let at = heap.GetCPUDescriptorHandleForHeapStart();
        gpu.device.CreateRenderTargetView(texture, None, at);
        let turn = |from, to| {
            let transition = D3D12_RESOURCE_TRANSITION_BARRIER {
                pResource: std::mem::ManuallyDrop::new(Some(texture.clone())),
                Subresource: D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES,
                StateBefore: from,
                StateAfter: to,
            };
            let mut barrier = D3D12_RESOURCE_BARRIER { Type: D3D12_RESOURCE_BARRIER_TYPE_TRANSITION, ..Default::default() };
            barrier.Anonymous.Transition = std::mem::ManuallyDrop::new(transition);
            list.ResourceBarrier(&[barrier]);
        };
        turn(D3D12_RESOURCE_STATE_COMMON, D3D12_RESOURCE_STATE_RENDER_TARGET);
        list.ClearRenderTargetView(at, &value, None);
        turn(D3D12_RESOURCE_STATE_RENDER_TARGET, D3D12_RESOURCE_STATE_COMMON);
    }
}

/// The middle of a picture of half floats.
fn middle(gpu: &Gpu, picture: &ID3D12Resource, [width, height]: [u32; 2]) -> [f32; 4] {
    let row = (width * 8).next_multiple_of(256);
    let back = super::super::testgpu::committed(&gpu.device, D3D12_HEAP_TYPE_READBACK, u64::from(row * height), D3D12_RESOURCE_FLAG_NONE);
    gpu.run(|list| {
        let foot = D3D12_SUBRESOURCE_FOOTPRINT { Format: DXGI_FORMAT_R16G16B16A16_FLOAT, Width: width, Height: height, Depth: 1, RowPitch: row };
        let to = D3D12_TEXTURE_COPY_LOCATION {
            pResource: std::mem::ManuallyDrop::new(Some(back.clone())),
            Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
            Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { PlacedFootprint: D3D12_PLACED_SUBRESOURCE_FOOTPRINT { Offset: 0, Footprint: foot } },
        };
        let from = D3D12_TEXTURE_COPY_LOCATION {
            pResource: std::mem::ManuallyDrop::new(Some(picture.clone())),
            Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
            Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: 0 },
        };
        // SAFETY: a texture at home and room for all of it.
        unsafe { list.CopyTextureRegion(&to, 0, 0, 0, &from, None) };
    });
    let mut at = std::ptr::null_mut();
    // SAFETY: memory the card is through with.
    let halves = unsafe {
        back.Map(0, None, Some(&mut at)).expect("mapped");
        at.cast::<u8>().add((row * (height / 2) + width / 2 * 8) as usize).cast::<[u16; 4]>().read()
    };
    // (What comes here is neither tiny nor endless.)
    halves.map(|h| if h & 0x7fff == 0 { 0.0 } else { f32::from_bits(u32::from(h & 0x8000) << 16 | ((u32::from(h & 0x7fff) << 13) + 0x3800_0000)) })
}

#[test]
fn a_picture_of_one_colour_is_larger_and_of_that_colour_afterwards() {
    let (Some(folder), Some(gpu)) = (std::env::var_os("HUSTLER_FSR").map(PathBuf::from), Gpu::get()) else { return };
    let (library, versions) = Library::load(&folder, &gpu.device).expect("the library");
    println!("for this card: {}", versions.join(", "));
    let library: &'static Library = Box::leak(Box::new(library));
    // (As the engine's: a high range, its depth the other way round, without an end, and its own word for how bright it is.)
    let flags = 1 | 1 << 3 | 1 << 4 | 1 << 5;
    let engines = Create { header: Header::of(CREATE), flags, render: DRAWN, output: SHOWN, message: None };
    // SAFETY: a description that is there for the call.
    let mut upscaler = unsafe { Upscaler::new(library, &gpu.device, (&raw const engines).cast()) }.expect("an upscaler");
    println!("it is {}", upscaler.name);

    let target = D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET;
    let colour = texture(&gpu.device, DRAWN, DXGI_FORMAT_R16G16B16A16_FLOAT, target);
    let depth = texture(&gpu.device, DRAWN, DXGI_FORMAT_R32_FLOAT, target);
    let motion = texture(&gpu.device, DRAWN, DXGI_FORMAT_R16G16_FLOAT, target);
    let output = texture(&gpu.device, SHOWN, DXGI_FORMAT_R16G16B16A16_FLOAT, target | D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS);
    gpu.run(|list| {
        fill(&gpu, list, &colour, [0.5, 0.25, 0.125, 1.0]);
        fill(&gpu, list, &depth, [0.25, 0.0, 0.0, 0.0]);
        fill(&gpu, list, &motion, [0.0; 4]);
        fill(&gpu, list, &output, [0.0; 4]);
    });
    let textures = [Some(colour), Some(depth), Some(motion), None, None, None, Some(output.clone())];
    for frame in 0..8 {
        let phase = [0.25, -0.25][frame % 2];
        let engines = Dispatch {
            header: Header::of(DISPATCH),
            list: std::ptr::null_mut(),
            textures: [Resource::NONE; TEXTURES],
            jitter: [phase, -phase],
            motion_scale: [DRAWN[0] as f32, DRAWN[1] as f32],
            render: DRAWN,
            output: SHOWN,
            sharpen: 0,
            sharpness: 0.0,
            frame_ms: 16.7,
            pre_exposure: 1.0,
            reset: u8::from(frame == 0),
            near_far: [f32::MAX, 0.1],
            angle: 0.9,
            metres: 1.0,
            flags: 0,
        };
        // SAFETY: textures that are there until the list has run.
        gpu.run(|list| assert_eq!(unsafe { upscaler.record(&engines, list, &textures, 0.0) }, DONE, "frame {frame}"));
    }
    let shown = middle(&gpu, &output, SHOWN);
    println!("the middle: {shown:?}");
    for (is, was) in shown.into_iter().zip([0.5, 0.25, 0.125]) {
        assert!((is - was).abs() < 0.03, "{shown:?}");
    }
    let mut phases = 0i32;
    let mut ask = [JITTER_PHASES, 0, u64::from(DRAWN[0]) | u64::from(SHOWN[0]) << 32, (&raw mut phases) as u64];
    // SAFETY: a question with room for its answer.
    assert_eq!(unsafe { upscaler.answer(ask.as_mut_ptr().cast()) }, DONE);
    assert!((16..=20).contains(&phases), "{phases} places within a pixel");
}

/// Bars of white on grey, the first from `from` on.
fn bars(gpu: &Gpu, list: &ID3D12GraphicsCommandList7, texture: &ID3D12Resource, [width, height]: [u32; 2], from: i32) {
    fill(gpu, list, texture, [0.2, 0.2, 0.2, 1.0]);
    // SAFETY: as in [`fill`].
    unsafe {
        let desc = D3D12_DESCRIPTOR_HEAP_DESC { Type: D3D12_DESCRIPTOR_HEAP_TYPE_RTV, NumDescriptors: 1, ..Default::default() };
        let heap: ID3D12DescriptorHeap = gpu.device.CreateDescriptorHeap(&desc).expect("a heap");
        let at = heap.GetCPUDescriptorHandleForHeapStart();
        gpu.device.CreateRenderTargetView(texture, None, at);
        use super::super::screen::{Use, barrier};
        barrier(list, texture, Use::Home, Use::Target);
        let all: Vec<_> = (-2..width as i32 / 128 + 2)
            .map(|i| from + 128 * i)
            .map(|x| windows::Win32::Foundation::RECT { left: x.max(0), top: 0, right: (x + 48).min(width as i32), bottom: height as i32 })
            .filter(|r| r.left < r.right)
            .collect();
        list.ClearRenderTargetView(at, &[0.9, 0.9, 0.9, 1.0], Some(&all));
        barrier(list, texture, Use::Target, Use::Home);
    }
}

/// How bright the row in the middle of a picture of eight bits a colour is.
fn row(gpu: &Gpu, picture: &ID3D12Resource, [width, height]: [u32; 2]) -> Vec<u8> {
    let pitch = (width * 4).next_multiple_of(256);
    let back = super::super::testgpu::committed(&gpu.device, D3D12_HEAP_TYPE_READBACK, u64::from(pitch * height), D3D12_RESOURCE_FLAG_NONE);
    gpu.run(|list| {
        let foot = D3D12_SUBRESOURCE_FOOTPRINT { Format: DXGI_FORMAT_R8G8B8A8_UNORM, Width: width, Height: height, Depth: 1, RowPitch: pitch };
        let to = D3D12_TEXTURE_COPY_LOCATION {
            pResource: std::mem::ManuallyDrop::new(Some(back.clone())),
            Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
            Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { PlacedFootprint: D3D12_PLACED_SUBRESOURCE_FOOTPRINT { Offset: 0, Footprint: foot } },
        };
        let from = D3D12_TEXTURE_COPY_LOCATION {
            pResource: std::mem::ManuallyDrop::new(Some(picture.clone())),
            Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
            Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: 0 },
        };
        // SAFETY: a texture at home and room for all of it.
        unsafe { list.CopyTextureRegion(&to, 0, 0, 0, &from, None) };
    });
    let mut at = std::ptr::null_mut();
    // SAFETY: memory the card is through with, read within the row.
    unsafe {
        back.Map(0, None, Some(&mut at)).expect("mapped");
        let first = at.cast::<u8>().add((pitch * (height / 2)) as usize);
        (0..width as usize).map(|x| first.add(4 * x).read()).collect()
    }
}

#[test]
fn a_picture_between_two_has_what_moves_half_way() {
    let (Some(folder), Some(gpu)) = (std::env::var_os("HUSTLER_FSR").map(PathBuf::from), Gpu::get()) else { return };
    let (library, _) = Library::load(&folder, &gpu.device).expect("the library");
    let library: &'static Library = Box::leak(Box::new(library));
    let versions = library.generators(&gpu.device);
    println!("for this card: {}", versions.join(", "));
    assert!(!versions.is_empty());
    const STEP: i32 = 16;
    let kind = DXGI_FORMAT_R8G8B8A8_UNORM;
    let mut generator = Generator::new(library, &gpu.device, SHOWN, kind, DRAWN, 1 << 3, false).expect("a generation");
    println!("it is {}", generator.name);
    let target = D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET;
    let picture = texture(&gpu.device, SHOWN, kind, target);
    let depth = texture(&gpu.device, DRAWN, DXGI_FORMAT_R32_FLOAT, target);
    let motion = texture(&gpu.device, DRAWN, DXGI_FORMAT_R16G16_FLOAT, target);
    let output = texture(&gpu.device, SHOWN, kind, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS);
    let eye = Eye { at: [0.0; 3], up: [0.0, 1.0, 0.0], right: [1.0, 0.0, 0.0], forward: [0.0, 0.0, -1.0] };
    for frame in 0..6 {
        gpu.run(|list| {
            bars(&gpu, list, &picture, SHOWN, 40 + STEP * frame);
            fill(&gpu, list, &depth, [0.25, 0.0, 0.0, 0.0]);
            // (Where a texel was before, in parts of the picture.)
            fill(&gpu, list, &motion, [-STEP as f32 / SHOWN[0] as f32, 0.0, 0.0, 0.0]);
            let of = Between {
                depth: &depth,
                motion: &motion,
                render: DRAWN,
                jitter: [0.0; 2],
                motion_scale: DRAWN.map(|n| n as f32),
                frame_ms: 16.7,
                near_far: [1000.0, 0.1],
                angle: 0.9,
                eye,
            };
            // SAFETY: textures that are there until the list has run.
            unsafe {
                let number = generator.prepare(list, SHOWN, &of, frame == 0).expect("a preparation");
                generator.generate(list, SHOWN, [&picture, &output], frame == 0, number).expect("a picture between");
            }
        });
    }
    let edges = |row: &[u8]| (200..700).filter(|&x| row[x - 1] < 128 && row[x] >= 128).collect::<Vec<_>>();
    let (now, between) = (edges(&row(&gpu, &picture, SHOWN)), edges(&row(&gpu, &output, SHOWN)));
    println!("bars begin at {now:?}, and between the frames at {between:?}");
    assert!(now.len() == between.len() && now.len() >= 3, "{now:?} {between:?}");
    for (now, between) in now.iter().zip(&between) {
        assert!((*now as i32 - *between as i32 - STEP / 2).abs() <= 2, "{now} {between}");
    }
    let said = gpu.complaints();
    assert!(said.is_empty(), "{}", said.join(" | "));
}

#[test]
fn a_folder_without_the_library_is_said() {
    let Some(gpu) = Gpu::get() else { return };
    let why = Library::load(&std::env::temp_dir().join("nothing of AMD's"), &gpu.device).err().expect("no library");
    assert!(why.contains(Library::FILE), "{why}");
}
