//! Where the time of AMD's upscaler goes: each of its passes timed on the card, off the game. For tests only.
//!
//! The library records into a list of ours and makes its pipelines from a device of ours, by the functions in their tables. Here those of the tables
//! are ours for as long as a test runs: every program it makes is noted (and written to `HUSTLER_FSR_OUT`), every dispatch gets a timestamp before and
//! behind it. With `HUSTLER_FSR_FORMS=<folder>` a program with a file `<hash>.dxil` there is made from that file instead.
use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};

use windows::Win32::System::Memory::{PAGE_PROTECTION_FLAGS, PAGE_READWRITE, VirtualProtect};
use windows::core::{GUID, HRESULT};

use super::*;

/// The places in the tables.
const DISPATCH_AT: usize = 14;
const PIPELINE_AT: usize = 25;
const BARRIER_AT: usize = 26;
const INDIRECT_AT: usize = 59;
const MAKE_AT: usize = 11;
const STREAM_AT: usize = 47;
const SIGNATURE_AT: usize = 16;
const READ_AT: usize = 18;
const WRITE_AT: usize = 19;
const COMMIT_AT: usize = 27;

static WERE: [AtomicUsize; 10] = [const { AtomicUsize::new(0) }; 10];
static ON: AtomicBool = AtomicBool::new(false);
/// Programs come from the other folder now, where it has them.
static OTHERS: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Debug, Default)]
struct Pass {
    program: u64,
    groups: [u32; 3],
    waits: u32,
}

#[derive(Default)]
struct Seen {
    pipelines: HashMap<usize, u64>,
    now: u64,
    waits: u32,
    passes: Vec<Pass>,
    queries: usize,
    swapped: usize,
    signatures: HashMap<usize, Vec<u8>>,
    written: std::collections::HashSet<usize>,
    /// Buffers shaders only read: where a view begins, how long it is.
    read: Vec<(ID3D12Resource, u64, u64)>,
}

static SEEN: Mutex<Option<Seen>> = Mutex::new(None);

fn seen<R>(f: impl FnOnce(&mut Seen) -> R) -> R {
    f(SEEN.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_default())
}

fn hash(code: &[u8]) -> u64 {
    code.iter().fold(0xcbf2_9ce4_8422_2325, |h, &b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3))
}

fn was<F: Copy>(i: usize) -> F {
    let at = WERE[i].load(SeqCst);
    assert!(at != 0 && size_of::<F>() == 8);
    // SAFETY: what stood in the table at that place, by the type its caller names.
    unsafe { std::mem::transmute_copy(&at) }
}

unsafe fn stamp(list: *mut c_void) {
    seen(|s| {
        if s.queries != 0 {
            let n = s.passes.len();
            // SAFETY: the list the call is for, and a heap of the test's.
            unsafe {
                let list = ID3D12GraphicsCommandList::from_raw_borrowed(&list).unwrap();
                let heap = s.queries as *mut c_void;
                list.EndQuery(ID3D12QueryHeap::from_raw_borrowed(&heap).unwrap(), D3D12_QUERY_TYPE_TIMESTAMP, n as u32);
            }
        }
    });
}

unsafe extern "system" fn dispatch(list: *mut c_void, x: u32, y: u32, z: u32) {
    let f: unsafe extern "system" fn(*mut c_void, u32, u32, u32) = was(0);
    // SAFETY: the call as it came.
    unsafe {
        if ON.load(SeqCst) {
            stamp(list);
            seen(|s| {
                let pass = Pass { program: s.now, groups: [x, y, z], waits: std::mem::take(&mut s.waits) };
                s.passes.push(pass);
            });
        }
        f(list, x, y, z);
    }
}

unsafe extern "system" fn pipeline(list: *mut c_void, state: *mut c_void) {
    let f: unsafe extern "system" fn(*mut c_void, *mut c_void) = was(1);
    if ON.load(SeqCst) {
        seen(|s| s.now = s.pipelines.get(&(state as usize)).copied().unwrap_or(1));
    }
    // SAFETY: the call as it came.
    unsafe { f(list, state) }
}

unsafe extern "system" fn barrier(list: *mut c_void, n: u32, all: *const D3D12_RESOURCE_BARRIER) {
    let f: unsafe extern "system" fn(*mut c_void, u32, *const D3D12_RESOURCE_BARRIER) = was(2);
    if ON.load(SeqCst) {
        seen(|s| s.waits += n);
    }
    // SAFETY: the call as it came.
    unsafe { f(list, n, all) }
}

type Indirect = unsafe extern "system" fn(*mut c_void, *mut c_void, u32, *mut c_void, u64, *mut c_void, u64);
unsafe extern "system" fn indirect(list: *mut c_void, how: *mut c_void, n: u32, from: *mut c_void, at: u64, count: *mut c_void, count_at: u64) {
    let f: Indirect = was(3);
    // SAFETY: the call as it came.
    unsafe {
        if ON.load(SeqCst) {
            stamp(list);
            seen(|s| {
                let pass = Pass { program: s.now, groups: [0; 3], waits: std::mem::take(&mut s.waits) };
                s.passes.push(pass);
            });
        }
        f(list, how, n, from, at, count, count_at);
    }
}

type Make = unsafe extern "system" fn(*mut c_void, *const D3D12_COMPUTE_PIPELINE_STATE_DESC, *const GUID, *mut *mut c_void) -> HRESULT;
unsafe extern "system" fn make(device: *mut c_void, desc: *const D3D12_COMPUTE_PIPELINE_STATE_DESC, kind: *const GUID, out: *mut *mut c_void) -> HRESULT {
    let f: Make = was(4);
    if !ON.load(SeqCst) {
        // SAFETY: the call as it came.
        return unsafe { f(device, desc, kind, out) };
    }
    // SAFETY: the call as it came, with another program in its description where there is one.
    unsafe {
        let mut own = std::ptr::read(desc);
        let code = std::slice::from_raw_parts(own.CS.pShaderBytecode.cast::<u8>(), own.CS.BytecodeLength);
        let which = hash(code);
        if let Some(folder) = std::env::var_os("HUSTLER_FSR_OUT") {
            let _ = std::fs::create_dir_all(&folder);
            let _ = std::fs::write(PathBuf::from(folder).join(format!("{which:016x}.dxil")), code);
        }
        let other = std::env::var_os("HUSTLER_FSR_FORMS").filter(|_| OTHERS.load(SeqCst)).and_then(|folder| std::fs::read(PathBuf::from(folder).join(format!("{which:016x}.dxil"))).ok());
        if let Some(other) = &other {
            own.CS = D3D12_SHADER_BYTECODE { pShaderBytecode: other.as_ptr().cast(), BytecodeLength: other.len() };
        }
        let answer = f(device, &own, kind, out);
        if answer.is_err() {
            println!("{which:016x}: not made ({answer:?}), {} bytes", own.CS.BytecodeLength);
        }
        let signature = std::mem::transmute_copy::<_, usize>(&own.pRootSignature);
        std::mem::forget(own);
        if answer.is_ok() {
            seen(|s| {
                s.pipelines.insert(*out as usize, which);
                s.swapped += usize::from(other.is_some());
                if let (Some(folder), Some(code)) = (std::env::var_os("HUSTLER_FSR_OUT"), s.signatures.get(&signature)) {
                    let _ = std::fs::write(PathBuf::from(folder).join(format!("{which:016x}.rs")), code);
                }
            });
        }
        answer
    }
}

type Sign = unsafe extern "system" fn(*mut c_void, u32, *const u8, usize, *const GUID, *mut *mut c_void) -> HRESULT;
unsafe extern "system" fn sign(device: *mut c_void, node: u32, code: *const u8, len: usize, kind: *const GUID, out: *mut *mut c_void) -> HRESULT {
    let f: Sign = was(6);
    // SAFETY: the call as it came, and its own words read again.
    unsafe {
        let answer = f(device, node, code, len, kind, out);
        if ON.load(SeqCst) && answer.is_ok() && !out.is_null() {
            seen(|s| s.signatures.insert(*out as usize, std::slice::from_raw_parts(code, len).to_vec()));
        }
        answer
    }
}

type Read = unsafe extern "system" fn(*mut c_void, *mut c_void, *const D3D12_SHADER_RESOURCE_VIEW_DESC, D3D12_CPU_DESCRIPTOR_HANDLE);
unsafe extern "system" fn read(device: *mut c_void, of: *mut c_void, desc: *const D3D12_SHADER_RESOURCE_VIEW_DESC, to: D3D12_CPU_DESCRIPTOR_HANDLE) {
    let f: Read = was(7);
    // SAFETY: the call as it came, and its own words read again.
    unsafe {
        if ON.load(SeqCst) && !of.is_null() && !desc.is_null() && (*desc).ViewDimension == D3D12_SRV_DIMENSION_BUFFER {
            let view = (*desc).Anonymous.Buffer;
            let texel = if view.StructureByteStride != 0 { u64::from(view.StructureByteStride) } else { 4 };
            let buffer = ID3D12Resource::from_raw_borrowed(&of).unwrap().clone();
            seen(|s| if !s.read.iter().any(|(r, ..)| *r == buffer) { s.read.push((buffer, view.FirstElement * texel, u64::from(view.NumElements) * texel)) });
        }
        f(device, of, desc, to);
    }
}

type Write = unsafe extern "system" fn(*mut c_void, *mut c_void, *mut c_void, *const D3D12_UNORDERED_ACCESS_VIEW_DESC, D3D12_CPU_DESCRIPTOR_HANDLE);
unsafe extern "system" fn write(device: *mut c_void, of: *mut c_void, count: *mut c_void, desc: *const D3D12_UNORDERED_ACCESS_VIEW_DESC, to: D3D12_CPU_DESCRIPTOR_HANDLE) {
    let f: Write = was(8);
    // SAFETY: the call as it came, and its own words read again.
    unsafe {
        if ON.load(SeqCst) && !of.is_null() && seen(|s| s.written.insert(of as usize)) {
            let r = ID3D12Resource::from_raw_borrowed(&of).unwrap();
            let d = r.GetDesc();
            let mut name = [0u16; 128];
            let mut len = 254u32;
            let _ = r.GetPrivateData(&windows::Win32::Graphics::Direct3D::WKPDID_D3DDebugObjectNameW, &mut len, Some(name.as_mut_ptr().cast()));
            let mut heap = D3D12_HEAP_PROPERTIES::default();
            let mut flags = D3D12_HEAP_FLAG_NONE;
            let committed = r.GetHeapProperties(Some(&mut heap), Some(&mut flags)).is_ok();
            println!("written: {:?} {}x{}x{} mips {} format {} layout {} flags {:#x} heap {committed} {:?} view format {} | {}", d.Dimension, d.Width, d.Height, d.DepthOrArraySize, d.MipLevels, d.Format.0, d.Layout.0, d.Flags.0, flags, if desc.is_null() { -1 } else { (*desc).Format.0 }, String::from_utf16_lossy(&name).trim_end_matches('\0'));
        }
        f(device, of, count, desc, to);
    }
}

type Commit = unsafe extern "system" fn(*mut c_void, *const D3D12_HEAP_PROPERTIES, D3D12_HEAP_FLAGS, *const D3D12_RESOURCE_DESC, D3D12_RESOURCE_STATES, *const D3D12_CLEAR_VALUE, *const GUID, *mut *mut c_void) -> HRESULT;
#[allow(clippy::too_many_arguments)]
unsafe extern "system" fn commit(device: *mut c_void, heap: *const D3D12_HEAP_PROPERTIES, flags: D3D12_HEAP_FLAGS, desc: *const D3D12_RESOURCE_DESC, state: D3D12_RESOURCE_STATES, clear: *const D3D12_CLEAR_VALUE, kind: *const GUID, out: *mut *mut c_void) -> HRESULT {
    let f: Commit = was(9);
    // SAFETY: the call as it came, but that a texture of the second upscaler's is not to be drawn into (it never is).
    unsafe {
        let mut own = *desc;
        let mut clear = clear;
        if ON.load(SeqCst) && OTHERS.load(SeqCst) && std::env::var_os("HUSTLER_FSR_PLAIN").is_some() && own.Dimension == D3D12_RESOURCE_DIMENSION_TEXTURE2D && own.Flags.contains(D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS) {
            own.Flags = D3D12_RESOURCE_FLAGS(own.Flags.0 & !D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET.0);
            clear = std::ptr::null();
        }
        f(device, heap, flags, &own, state, clear, kind, out)
    }
}

type Stream = unsafe extern "system" fn(*mut c_void, *const c_void, *const GUID, *mut *mut c_void) -> HRESULT;
unsafe extern "system" fn stream(device: *mut c_void, desc: *const c_void, kind: *const GUID, out: *mut *mut c_void) -> HRESULT {
    let f: Stream = was(5);
    if ON.load(SeqCst) {
        println!("a pipeline is made of a stream");
    }
    // SAFETY: the call as it came.
    unsafe { f(device, desc, kind, out) }
}

/// Puts ours into the tables, once.
unsafe fn stand_in(gpu: &Gpu) {
    let put = |object: *mut c_void, places: &[(usize, usize, usize)]| {
        // SAFETY: a table of that many functions at least (a device and a list of today's).
        unsafe {
            let table = *object.cast::<*mut usize>();
            for &(at, i, ours) in places {
                let slot = table.add(at);
                if *slot == ours {
                    continue;
                }
                let mut before = PAGE_PROTECTION_FLAGS(0);
                VirtualProtect(slot.cast(), 8, PAGE_READWRITE, &mut before).unwrap();
                WERE[i].store(*slot, SeqCst);
                *slot = ours;
                VirtualProtect(slot.cast(), 8, before, &mut before).unwrap();
            }
        }
    };
    let device: ID3D12Device2 = gpu.device.cast().unwrap();
    put(device.as_raw(), &[(MAKE_AT, 4, make as *const () as usize), (STREAM_AT, 5, stream as *const () as usize), (SIGNATURE_AT, 6, sign as *const () as usize), (READ_AT, 7, read as *const () as usize), (WRITE_AT, 8, write as *const () as usize), (COMMIT_AT, 9, commit as *const () as usize)]);
    gpu.run(|list| {
        let ours = [(DISPATCH_AT, 0, dispatch as *const () as usize), (PIPELINE_AT, 1, pipeline as *const () as usize), (BARRIER_AT, 2, barrier as *const () as usize), (INDIRECT_AT, 3, indirect as *const () as usize)];
        put(list.as_raw(), &ours);
    });
}

/// All of a picture, as it lies there.
pub(super) fn whole(gpu: &Gpu, picture: &ID3D12Resource, [width, height]: [u32; 2]) -> Vec<u8> {
    // SAFETY: a texture that is there.
    let format = unsafe { picture.GetDesc() }.Format;
    let row = (width * if format == DXGI_FORMAT_R16G16B16A16_FLOAT { 8 } else { 4 }).next_multiple_of(256);
    let back = super::super::super::testgpu::committed(&gpu.device, D3D12_HEAP_TYPE_READBACK, u64::from(row) * u64::from(height), D3D12_RESOURCE_FLAG_NONE);
    let foot = D3D12_SUBRESOURCE_FOOTPRINT { Format: format, Width: width, Height: height, Depth: 1, RowPitch: row };
    let to = D3D12_TEXTURE_COPY_LOCATION { pResource: std::mem::ManuallyDrop::new(Some(back.clone())), Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT, Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { PlacedFootprint: D3D12_PLACED_SUBRESOURCE_FOOTPRINT { Offset: 0, Footprint: foot } } };
    let from = D3D12_TEXTURE_COPY_LOCATION { pResource: std::mem::ManuallyDrop::new(Some(picture.clone())), Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX, Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: 0 } };
    // SAFETY: a texture at home and room for all of it, read when the card is through.
    unsafe {
        gpu.run(|list| list.CopyTextureRegion(&to, 0, 0, 0, &from, None));
        let mut at = std::ptr::null_mut();
        back.Map(0, None, Some(&mut at)).expect("mapped");
        std::slice::from_raw_parts(at.cast::<u8>(), (row * height) as usize).to_vec()
    }
}

/// Every pass of an upscaling to 3840x2160, by its program: groups, milliseconds. `HUSTLER_FSR_PICK=4.1`: that version. `HUSTLER_FSR_PICTURE=<file>`:
/// the last picture, to hold against another run's: the frames given are the same in every run.
#[test]
#[ignore = "prints times"]
fn the_passes_of_an_upscaling() {
    const FRAMES: usize = 60;
    const ROOM: u32 = 256;
    let (drawn, shown) = ([1920u32, 1080u32], [3840u32, 2160u32]);
    let (Some(folder), Some(gpu)) = (std::env::var_os("HUSTLER_FSR").map(PathBuf::from), Gpu::get()) else { return };
    // SAFETY: nobody else records or makes pipelines in this process now.
    unsafe { stand_in(&gpu) };
    let (mut library, _) = Library::load(&folder, &gpu.device).expect("the library");
    let pick = std::env::var("HUSTLER_FSR_PICK").unwrap_or_else(|_| "4.1".into());
    let (id, name) = library.versions(&gpu.device, CREATE).into_iter().find(|(_, n)| n.starts_with(&pick)).expect("that version");
    library.pick = id;
    let library: &'static Library = Box::leak(Box::new(library));
    let engines = Create { header: Header::of(CREATE), flags: 0x29, render: drawn, output: shown, message: None };
    // One with the library's own programs, one with the other folder's: they take turns, so both see the same clock.
    let sides = 1 + usize::from(std::env::var_os("HUSTLER_FSR_FORMS").is_some());
    ON.store(true, SeqCst);
    // SAFETY: a description that is there for the call.
    let mut upscalers: Vec<Upscaler> = (0..sides).map(|side| unsafe { OTHERS.store(side == 1, SeqCst); Upscaler::new(library, &gpu.device, (&raw const engines).cast()) }.expect("an upscaler")).collect();
    ON.store(false, SeqCst);

    let target = D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET;
    let formats = [DXGI_FORMAT_R16G16B16A16_FLOAT, DXGI_FORMAT_R32_FLOAT, DXGI_FORMAT_R16G16_FLOAT];
    let given: Vec<[ID3D12Resource; 3]> = (0..4).map(|_| formats.map(|f| texture(&gpu.device, drawn, f, target))).collect();
    // (The engine's own output is of the shared exponent's kind. `HUSTLER_FSR_WIDE=1`: half floats.)
    let onto = if std::env::var_os("HUSTLER_FSR_WIDE").is_some() { DXGI_FORMAT_R16G16B16A16_FLOAT } else { DXGI_FORMAT_R9G9B9E5_SHAREDEXP };
    let outputs: Vec<ID3D12Resource> = (0..sides).map(|side| texture(&gpu.device, shown, onto, if side == 1 && std::env::var("HUSTLER_FSR_PLAIN").is_ok_and(|v| v == "1") { D3D12_RESOURCE_FLAG_NONE } else { target } | D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS)).collect();
    // Four pictures by turns: soft shapes, hard edges and noise, moving by three and a half pixels a frame.
    let half = |v: f32| -> u16 { if v <= 6.2e-5 { 0 } else { ((v.to_bits() - 0x3800_0000) >> 13) as u16 } };
    let (w, h) = (drawn[0] as usize, drawn[1] as usize);
    for (n, given) in given.iter().enumerate() {
        let (mut colour, mut depth, mut motion) = (Vec::with_capacity(w * h * 8), Vec::with_capacity(w * h * 4), Vec::with_capacity(w * h * 4));
        for y in 0..h {
            for x in 0..w {
                let (u, v) = (x as f32 - 3.5 * n as f32, y as f32);
                let noise = ((x.wrapping_mul(0x9E37_79B1) ^ y.wrapping_mul(0x85EB_CA77) ^ n.wrapping_mul(0xC2B2_AE3D)).wrapping_mul(0x27D4_EB2F) >> 7 & 0xff) as f32 / 255.0;
                let soft = 0.5 + 0.5 * (u * 0.013).sin() * (v * 0.021).cos();
                let hard = if ((u * 0.11 + v * 0.05).rem_euclid(9.0)) < 1.0 { 3.0 } else { 0.0 };
                let grain = if x > w / 2 { noise * 0.3 } else { 0.0 };
                for c in [soft + hard + grain, soft * 0.6 + hard + grain, 0.1 + grain + hard * 0.2] {
                    colour.extend(half(c).to_le_bytes());
                }
                colour.extend(half(1.0).to_le_bytes());
                depth.extend((0.002 + 0.02 * if hard > 0.0 { 1.0f32 } else { soft }).to_le_bytes());
                let across: u16 = half(3.5 / drawn[0] as f32) | 0x8000;
                motion.extend(across.to_le_bytes());
                motion.extend(0u16.to_le_bytes());
            }
        }
        put(&gpu, &given[0], drawn, formats[0], 8, &colour);
        put(&gpu, &given[1], drawn, formats[1], 4, &depth);
        put(&gpu, &given[2], drawn, formats[2], 4, &motion);
    }
    // SAFETY: plain creations; everything outlives the lists, which are waited for.
    let (heap, answers, rate) = unsafe {
        let mut heap: Option<ID3D12QueryHeap> = None;
        gpu.device.CreateQueryHeap(&D3D12_QUERY_HEAP_DESC { Type: D3D12_QUERY_HEAP_TYPE_TIMESTAMP, Count: ROOM, NodeMask: 0 }, &mut heap).unwrap();
        (heap.unwrap(), super::super::super::testgpu::committed(&gpu.device, D3D12_HEAP_TYPE_READBACK, u64::from(ROOM) * 8, D3D12_RESOURCE_FLAG_NONE), gpu.queue.GetTimestampFrequency().unwrap() as f64 / 1000.0)
    };
    let mut times: Vec<Vec<Vec<f64>>> = vec![Vec::new(); sides];
    let mut passes = Vec::new();
    let mut all = vec![Vec::new(); sides];
    let halton = |mut i: usize, b: usize| { let (mut f, mut r) = (1.0, 0.0); while i > 0 { f /= b as f32; r += f * (i % b) as f32; i /= b; } r - 0.5 };
    for (frame, side) in (0..FRAMES).flat_map(|f| (0..sides).map(move |s| (f, if f % 2 == 0 { s } else { sides - 1 - s }))) {
        OTHERS.store(side == 1, SeqCst);
        let textures = [Some(given[frame % 4][0].clone()), Some(given[frame % 4][1].clone()), Some(given[frame % 4][2].clone()), None, None, None, Some(outputs[side].clone())];
        let engines = Dispatch {
            header: Header::of(DISPATCH), list: std::ptr::null_mut(), textures: [Resource::NONE; TEXTURES],
            jitter: [halton(frame % 32 + 1, 2), halton(frame % 32 + 1, 3)], motion_scale: [drawn[0] as f32, drawn[1] as f32], render: drawn, output: shown,
            sharpen: 0, sharpness: 0.0, frame_ms: 33.3, pre_exposure: 1.0, reset: u8::from(frame == 0),
            near_far: [10000.0, 0.15], angle: 0.56, metres: 1.0, flags: 0,
        };
        seen(|s| (s.passes, s.waits, s.queries) = (Vec::new(), 0, heap.as_raw() as usize));
        gpu.run(|list| {
            ON.store(true, SeqCst);
            // SAFETY: textures that are there until the list has run.
            assert_eq!(unsafe { upscalers[side].record(&engines, list, &textures, 0.0) }, DONE, "frame {frame}");
            ON.store(false, SeqCst);
            let n = seen(|s| s.passes.len()) as u32;
            // SAFETY: as above.
            unsafe {
                list.EndQuery(&heap, D3D12_QUERY_TYPE_TIMESTAMP, n);
                list.ResolveQueryData(&heap, D3D12_QUERY_TYPE_TIMESTAMP, 0, n + 1, &answers, 0);
            }
        });
        passes = seen(|s| s.passes.clone());
        let mut at = std::ptr::null_mut();
        // SAFETY: memory the card is through with.
        let marks = unsafe {
            answers.Map(0, None, Some(&mut at)).unwrap();
            std::slice::from_raw_parts(at.cast::<u64>(), passes.len() + 1).to_vec()
        };
        if frame >= FRAMES / 3 {
            times[side].push(marks.windows(2).map(|m| m[1].saturating_sub(m[0]) as f64 / rate).collect());
            all[side].push((marks[passes.len()] - marks[0]) as f64 / rate);
        }
    }
    let middle = |mut v: Vec<f64>| { v.sort_by(f64::total_cmp); v[v.len() / 2] };
    println!("{name}: {} programs, {} of them from the other folder", seen(|s| s.pipelines.len()), seen(|s| s.swapped));
    for (i, pass) in passes.iter().enumerate() {
        let [x, y, z] = pass.groups;
        let of: Vec<String> = times.iter().map(|t| format!("{:.4}", middle(t.iter().map(|t| t[i]).collect()))).collect();
        println!("pass {i:2} {:016x} groups {x}x{y}x{z} waits {} ms {}", pass.program, pass.waits, of.join(" "));
    }
    // (Frame against frame: what changes for both takes no part.)
    if let [own, other] = &all[..] {
        println!("other less own: {:+.4} ms in the middle of {} pairs", middle(own.iter().zip(other).map(|(a, b)| b - a).collect()), own.len());
    }
    for all in &all {
        println!("all: {:.4} ms, the least {:.4}", middle(all.clone()), all.iter().copied().fold(f64::MAX, f64::min));
    }
    for (n, (buffer, at, len)) in seen(|s| std::mem::take(&mut s.read)).into_iter().enumerate() {
        // SAFETY: a buffer that is there.
        let desc = unsafe { buffer.GetDesc() };
        println!("a buffer that is read: number {n}, {} bytes, seen from {at} on, {len} long", desc.Width);
        if let (Some(folder), true) = (std::env::var_os("HUSTLER_FSR_OUT"), desc.Width < 16 << 20) {
            std::fs::write(PathBuf::from(folder).join(format!("read-{n}.bin")), gpu.read_buffer(&buffer, 0, desc.Width)).unwrap();
        }
    }
    let pictures: Vec<Vec<u8>> = outputs.iter().map(|o| whole(&gpu, o, shown)).collect();
    println!("the pictures: {}", pictures.iter().map(|p| format!("{:016x}", hash(p))).collect::<Vec<_>>().join(" "));
    if let Some(file) = std::env::var_os("HUSTLER_FSR_PICTURE") {
        std::fs::write(file, pictures.last().unwrap()).unwrap();
    }
}
