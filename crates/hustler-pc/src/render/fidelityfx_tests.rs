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

/// Clears a square of one, from home and back.
fn spot(gpu: &Gpu, list: &ID3D12GraphicsCommandList7, texture: &ID3D12Resource, [x, y]: [i32; 2], side: i32, value: [f32; 4]) {
    use super::super::screen::{Use, barrier};
    // SAFETY: as in [`fill`].
    unsafe {
        let desc = D3D12_DESCRIPTOR_HEAP_DESC { Type: D3D12_DESCRIPTOR_HEAP_TYPE_RTV, NumDescriptors: 1, ..Default::default() };
        let heap: ID3D12DescriptorHeap = gpu.device.CreateDescriptorHeap(&desc).expect("a heap");
        let at = heap.GetCPUDescriptorHandleForHeapStart();
        gpu.device.CreateRenderTargetView(texture, None, at);
        barrier(list, texture, Use::Home, Use::Target);
        list.ClearRenderTargetView(at, &value, Some(&[windows::Win32::Foundation::RECT { left: x, top: y, right: x + side, bottom: y + side }]));
        barrier(list, texture, Use::Target, Use::Home);
    }
}

/// The first colour of every pixel of a picture of half floats, as its bits.
fn reds(gpu: &Gpu, picture: &ID3D12Resource, [width, height]: [u32; 2]) -> Vec<u16> {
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
    // SAFETY: memory the card is through with, read within the picture.
    unsafe {
        back.Map(0, None, Some(&mut at)).expect("mapped");
        let first = at.cast::<u8>().cast_const();
        (0..height as usize).flat_map(|y| (0..width as usize).map(move |x| (x, y))).map(|(x, y)| first.add(y * row as usize + x * 8).cast::<u16>().read()).collect()
    }
}

/// What a pixel that is no number, or far too bright, or moved by nonsense, leaves in the larger picture, by each version of the library's.
/// Something to look at, not a claim (`--ignored --nocapture`): `HUSTLER_FSR=<the folder of AMD's libraries>`.
#[test]
#[ignore = "prints what bad pixels leave"]
fn what_bad_pixels_leave_in_the_larger_picture() {
    const DRAWN: [u32; 2] = [1920, 1088];
    const SHOWN: [u32; 2] = [3840, 2160];
    let (Some(folder), Some(gpu)) = (std::env::var_os("HUSTLER_FSR").map(PathBuf::from), Gpu::get()) else { return };
    let (library, _) = Library::load(&folder, &gpu.device).expect("the library");
    let ids = library.versions(&gpu.device, CREATE);
    let (nan, inf) = (f32::NAN, f32::INFINITY);
    // (Which picture: 0 colour, 1 depth, 2 motion.)
    let bad: [(&str, usize, [f32; 4]); 10] = [
        ("nothing", 9, [0.0; 4]),
        ("colour: no number", 0, [nan, nan, nan, 1.0]),
        ("colour: without end", 0, [inf, inf, inf, 1.0]),
        ("colour: 60000", 0, [60000.0, 60000.0, 60000.0, 1.0]),
        ("colour: -60000", 0, [-60000.0, -60000.0, -60000.0, 1.0]),
        ("depth: no number", 1, [nan, 0.0, 0.0, 0.0]),
        ("depth: 4", 1, [4.0, 0.0, 0.0, 0.0]),
        ("motion: no number", 2, [nan, nan, 0.0, 0.0]),
        ("motion: without end", 2, [inf, inf, 0.0, 0.0]),
        ("motion: 0.06 down", 2, [0.0, 0.06, 0.0, 0.0]),
    ];
    for (id, name) in ids {
        let (mut library, _) = Library::load(&folder, &gpu.device).expect("the library");
        library.pick = id;
        let library: &'static Library = Box::leak(Box::new(library));
        for (what, which, value) in bad {
            let engines = Create { header: Header::of(CREATE), flags: 0x29, render: DRAWN, output: SHOWN, message: None };
            // SAFETY: a description that is there for the call.
            let mut upscaler = match unsafe { Upscaler::new(library, &gpu.device, (&raw const engines).cast()) } {
                Ok(upscaler) => upscaler,
                Err(why) => { println!("{name}: not made ({why})"); break }
            };
            let target = D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET;
            let given = [DXGI_FORMAT_R16G16B16A16_FLOAT, DXGI_FORMAT_R32_FLOAT, DXGI_FORMAT_R16G16_FLOAT].map(|f| texture(&gpu.device, DRAWN, f, target));
            let output = texture(&gpu.device, SHOWN, DXGI_FORMAT_R16G16B16A16_FLOAT, target | D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS);
            let textures = [Some(given[0].clone()), Some(given[1].clone()), Some(given[2].clone()), None, None, None, Some(output.clone())];
            let mut last = Vec::new();
            for frame in 0..12 {
                gpu.run(|list| {
                    fill(&gpu, list, &given[0], [0.25, 0.25, 0.25, 1.0]);
                    fill(&gpu, list, &given[1], [0.01, 0.0, 0.0, 0.0]);
                    fill(&gpu, list, &given[2], [0.0; 4]);
                    // (Something the motion can move: a brighter field.)
                    spot(&gpu, list, &given[0], [960, 500], 40, [0.5, 0.5, 0.5, 1.0]);
                    if which < 3 {
                        spot(&gpu, list, &given[which], [600, 300], 1, value);
                        spot(&gpu, list, &given[which], [1400, 700], 4, value);
                    }
                });
                let phase = [0.25, -0.25][frame % 2];
                let engines = Dispatch {
                    header: Header::of(DISPATCH), list: std::ptr::null_mut(), textures: [Resource::NONE; TEXTURES],
                    jitter: [phase, -phase], motion_scale: [DRAWN[0] as f32, DRAWN[1] as f32], render: DRAWN, output: SHOWN,
                    sharpen: 0, sharpness: 0.0, frame_ms: 33.3, pre_exposure: 1.0, reset: u8::from(frame == 0),
                    near_far: [10000.0, 0.15], angle: 0.56, metres: 1.0, flags: 0,
                };
                // SAFETY: textures that are there until the list has run.
                gpu.run(|list| assert_eq!(unsafe { upscaler.record(&engines, list, &textures, 0.0) }, DONE, "frame {frame}"));
                if frame == 1 || frame == 11 {
                    last = reds(&gpu, &output, SHOWN);
                    let w = SHOWN[0] as usize;
                    // Pixels that are not near 0.25, away from the brighter field, about each of the two spots.
                    let about = |[cx, cy]: [usize; 2]| {
                        let (mut bx, mut n) = ([usize::MAX, 0, usize::MAX, 0], [0usize; 3]);
                        for y in cy.saturating_sub(400)..(cy + 400).min(2160) {
                            for x in cx.saturating_sub(400)..(cx + 400).min(w) {
                                let b = last[y * w + x];
                                let end = b & 0x7c00 == 0x7c00;
                                if (0x3300..=0x3500).contains(&b) { continue }
                                n[if end { 2 } else { usize::from(b & 0x8000 == 0 && b > 0x3400) }] += 1;
                                bx = [bx[0].min(x), bx[1].max(x), bx[2].min(y), bx[3].max(y)];
                            }
                        }
                        if n == [0; 3] { "-".to_owned() } else { format!("{} wide, {} high; darker {} brighter {} no number or endless {}", bx[1] + 1 - bx[0], bx[3] + 1 - bx[2], n[0], n[1], n[2]) }
                    };
                    println!("{name} | {what} | frame {frame} | 1 pixel: {} | 4x4: {}", about([1200, 600]), about([2800, 1400]));
                }
            }
            drop(last);
        }
    }
}

/// Lays texels into a texture, from home and back.
fn put(gpu: &Gpu, texture: &ID3D12Resource, [width, height]: [u32; 2], format: DXGI_FORMAT, texel: usize, bytes: &[u8]) {
    let row = (width as usize * texel).next_multiple_of(256);
    let up = super::super::testgpu::committed(&gpu.device, D3D12_HEAP_TYPE_UPLOAD, (row * height as usize) as u64, D3D12_RESOURCE_FLAG_NONE);
    let mut at = std::ptr::null_mut();
    // SAFETY: memory of the upload's own size, written within it before the list runs.
    unsafe {
        up.Map(0, None, Some(&mut at)).expect("mapped");
        for (y, line) in bytes.chunks_exact(width as usize * texel).enumerate() {
            std::ptr::copy_nonoverlapping(line.as_ptr(), at.cast::<u8>().add(y * row), line.len());
        }
        up.Unmap(0, None);
    }
    let footprint = D3D12_PLACED_SUBRESOURCE_FOOTPRINT { Offset: 0, Footprint: D3D12_SUBRESOURCE_FOOTPRINT { Format: format, Width: width, Height: height, Depth: 1, RowPitch: row as u32 } };
    let from = D3D12_TEXTURE_COPY_LOCATION { pResource: std::mem::ManuallyDrop::new(Some(up.clone())), Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT, Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { PlacedFootprint: footprint } };
    let to = D3D12_TEXTURE_COPY_LOCATION { pResource: std::mem::ManuallyDrop::new(Some(texture.clone())), Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX, Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: 0 } };
    // SAFETY: a texture at home and an upload as large as it.
    gpu.run(|list| unsafe { list.CopyTextureRegion(&to, 0, 0, 0, &from, None) });
}

fn of_half(h: u16) -> f32 {
    let (e, m) = (i32::from(h >> 10 & 31), f32::from(h & 1023));
    let v = if e == 0 { m / 16_777_216.0 } else { (1.0 + m / 1024.0) * 2f32.powi(e - 15) };
    if h & 0x8000 == 0 { v } else { -v }
}

/// A straight wire in a picture of 3840x2160: a place on it, its direction, half its width.
#[derive(Clone, Copy)]
struct Wire([f32; 2], [f32; 2], f32);

/// Does it make a difference to thin wires that the engine draws 1088 rows for 2160, 1.985 to one, and not 1080? Drawn by the processor as a card does
/// it, one place looked at in each pixel, with the camera moved within the pixel; upscaled by each version; held against what was meant. Something
/// to look at, not a claim (`--ignored --nocapture`): `HUSTLER_FSR=<the folder of AMD's libraries>`.
#[test]
#[ignore = "prints how whole thin wires are"]
fn thin_wires_by_the_rows_they_are_drawn_with() {
    const FRAMES: usize = 34;
    let (Some(folder), Some(gpu)) = (std::env::var_os("HUSTLER_FSR").map(PathBuf::from), Gpu::get()) else { return };
    let (library, _) = Library::load(&folder, &gpu.device).expect("the library");
    let halton = |mut i: usize, b: usize| { let (mut f, mut r) = (1.0, 0.0); while i > 0 { f /= b as f32; r += f * (i % b) as f32; i /= b; } r - 0.5 };
    // 48 wires: twelve directions, four widths; each long enough for 300 places along it.
    let wires: Vec<Wire> = (0..48).map(|i| {
        let a = (i % 12) as f32 * std::f32::consts::PI / 12.0 + 0.07;
        Wire([260.0 + 430.0 * (i % 8) as f32 + 13.7 * i as f32 % 9.0, 230.0 + 330.0 * (i / 8) as f32 + 0.37 * i as f32], [a.cos(), a.sin()], [0.35, 0.5, 0.75, 1.0][i / 12])
    }).collect();
    const LONG: f32 = 150.0;
    let inside = |p: [f32; 2], w: &Wire| {
        let d = [p[0] - w.0[0], p[1] - w.0[1]];
        (d[0] * w.1[0] + d[1] * w.1[1]).abs() < LONG && (d[1] * w.1[0] - d[0] * w.1[1]).abs() < w.2
    };
    let only = std::env::var("HUSTLER_WIRES").unwrap_or_default();
    for (id, name) in library.versions(&gpu.device, CREATE).into_iter().filter(|(_, n)| only.is_empty() && !n.starts_with('2') || !only.is_empty() && n.starts_with(&only)) {
        let (mut own, _) = Library::load(&folder, &gpu.device).expect("the library");
        own.pick = id;
        let own: &'static Library = Box::leak(Box::new(own));
        for (drawn, shown) in [([1920u32, 1080u32], [3840u32, 2160u32]), ([1920, 1088], [3840, 2160]), ([1920, 1088], [3840, 2176]), ([2560, 1440], [3840, 2160])] {
            for step in [[0.0f32, 0.0], [0.62, 0.41]] {
                let engines = Create { header: Header::of(CREATE), flags: 0x29, render: drawn, output: shown, message: None };
                // SAFETY: a description that is there for the call.
                let mut upscaler = unsafe { Upscaler::new(own, &gpu.device, (&raw const engines).cast()) }.expect("an upscaler");
                let target = D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET;
                let formats = [DXGI_FORMAT_R16G16B16A16_FLOAT, DXGI_FORMAT_R32_FLOAT, DXGI_FORMAT_R16G16_FLOAT];
                let given = formats.map(|f| texture(&gpu.device, drawn, f, target));
                let output = texture(&gpu.device, shown, DXGI_FORMAT_R16G16B16A16_FLOAT, target | D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS);
                let textures = [Some(given[0].clone()), Some(given[1].clone()), Some(given[2].clone()), None, None, None, Some(output.clone())];
                // (Pixels of the picture for one drawn; the scene is 3840x2160 whatever it is shown in.)
                let (w, h, by) = (drawn[0] as usize, drawn[1] as usize, [3840.0 / drawn[0] as f32, 2160.0 / drawn[1] as f32]);
                gpu.run(|list| fill(&gpu, list, &given[2], [-step[0] / 3840.0, -step[1] / 2160.0, 0.0, 0.0]));
                let [dark, light] = [[0x2E66u16, 0x2E66, 0x2E66, 0x3C00], [0x3A00, 0x3A00, 0x3A00, 0x3C00]].map(|c| c.map(u16::to_le_bytes).concat());
                let phases = 8 * (shown[0] * shown[0]).div_ceil(drawn[0] * drawn[0]) as usize;
                let moved = |frame: usize| [step[0] * frame as f32, step[1] * frame as f32];
                for frame in 0..FRAMES {
                    let jitter = [halton(frame % phases + 1, 2), halton(frame % phases + 1, 3)];
                    let (mut colour, mut depth) = (dark.repeat(w * h), 0.01f32.to_le_bytes().repeat(w * h));
                    for wire in &wires {
                        let m = moved(frame);
                        let wire = Wire([wire.0[0] + m[0], wire.0[1] + m[1]], wire.1, wire.2);
                        let from = |c: usize, n: usize| (((wire.0[c] - LONG - 4.0) / by[c]).max(0.0) as usize, (((wire.0[c] + LONG + 4.0) / by[c]) as usize).min(n - 1));
                        let ((x0, x1), (y0, y1)) = (from(0, w), from(1, h));
                        for y in y0..=y1 {
                            for x in x0..=x1 {
                                if inside([(x as f32 + 0.5 - jitter[0]) * by[0], (y as f32 + 0.5 - jitter[1]) * by[1]], &wire) {
                                    colour[(y * w + x) * 8..][..8].copy_from_slice(&light);
                                    depth[(y * w + x) * 4..][..4].copy_from_slice(&0.02f32.to_le_bytes());
                                }
                            }
                        }
                    }
                    put(&gpu, &given[0], drawn, formats[0], 8, &colour);
                    put(&gpu, &given[1], drawn, formats[1], 4, &depth);
                    let engines = Dispatch {
                        header: Header::of(DISPATCH), list: std::ptr::null_mut(), textures: [Resource::NONE; TEXTURES],
                        jitter, motion_scale: [drawn[0] as f32, drawn[1] as f32], render: drawn, output: shown,
                        sharpen: 0, sharpness: 0.0, frame_ms: 33.3, pre_exposure: 1.0, reset: u8::from(frame == 0),
                        near_far: [10000.0, 0.15], angle: 0.56, metres: 1.0, flags: 0,
                    };
                    // SAFETY: textures that are there until the list has run.
                    gpu.run(|list| assert_eq!(unsafe { upscaler.record(&engines, list, &textures, 0.0) }, DONE, "frame {frame}"));
                }
                let seen: Vec<f32> = reds(&gpu, &output, shown).into_iter().map(of_half).collect();
                let (sw, tall) = (shown[0] as usize, shown[1] as f32 / 2160.0);
                let at = |p: [f32; 2]| {
                    let (x, y) = (p[0] - 0.5, p[1] * tall - 0.5);
                    let (x0, y0, fx, fy) = (x as usize, y as usize, x.fract(), y.fract());
                    let s = |x: usize, y: usize| seen[y * sw + x];
                    (s(x0, y0) * (1.0 - fx) + s(x0 + 1, y0) * fx) * (1.0 - fy) + (s(x0, y0 + 1) * (1.0 - fx) + s(x0 + 1, y0 + 1) * fx) * fy
                };
                // Of each wire: how bright it is across, summed (what does not depend on how sharp it is), at 240 places along it: how much that
                // changes from place to place, for one of its mean.
                let mut kinds = [[0.0f32; 3]; 2];
                for wire in &wires {
                    let m = moved(FRAMES - 1);
                    let light: Vec<f32> = (0..240).map(|i| {
                        let along = i as f32 - 119.5;
                        (-6..=6).map(|o| { let o = o as f32 * 0.5; at([wire.0[0] + m[0] + along * wire.1[0] - o * wire.1[1], wire.0[1] + m[1] + along * wire.1[1] + o * wire.1[0]]) - 0.1 }).sum::<f32>() * 0.5
                    }).collect();
                    let mean = light.iter().sum::<f32>() / 240.0;
                    let rough = (light.iter().map(|l| (l - mean) * (l - mean)).sum::<f32>() / 240.0).sqrt() / mean.max(1e-3);
                    let k = &mut kinds[usize::from(wire.1[0].abs() < std::f32::consts::FRAC_1_SQRT_2)];
                    *k = [k[0] + rough, k[1] + mean / (2.0 * wire.2 * 0.65), k[2] + 1.0];
                }
                let [flat, steep] = kinds.map(|k| (100.0 * k[0] / k[2], 100.0 * k[1] / k[2]));
                println!("{name} | {}x{} to {}x{} | {} | uneven along: flat wires {:.1}%, steep {:.1}% | light kept: flat {:.0}%, steep {:.0}%",
                    drawn[0], drawn[1], shown[0], shown[1], if step == [0.0; 2] { "still " } else { "moving" }, flat.0, steep.0, flat.1, steep.1);
            }
        }
    }
}

#[path = "fidelityfx_passes.rs"]
mod passes;
