//! What the window shows, read back from its buffers, for a window nobody sees.
use windows::Win32::UI::WindowsAndMessaging::{CreateWindowExW, WINDOW_EX_STYLE, WS_POPUP};
use windows::core::w;

use super::super::testgpu::{Gpu, committed};
use super::*;

/// Keeps what the window shows of every frame.
#[derive(Clone, Default)]
struct Every(Arc<Mutex<Vec<Shot>>>);

impl Shots for Every {
    fn wants(&self, _: u64) -> bool {
        true
    }
    fn take(&self, _: u64, shot: Shot) {
        lock(&self.0).push(shot);
    }
}

struct Never;

impl Shots for Never {
    fn wants(&self, _: u64) -> bool {
        false
    }
    fn take(&self, _: u64, _: Shot) {
        unreachable!()
    }
}

fn hidden([width, height]: [u32; 2]) -> Option<usize> {
    // SAFETY: a plain creation, with a class of the system's.
    unsafe { CreateWindowExW(WINDOW_EX_STYLE(0), w!("STATIC"), w!(""), WS_POPUP, 0, 0, width as i32, height as i32, None, None, None, None) }
        .ok()
        .map(|w| w.0 as usize)
}

/// A texture of the engine's object `object` with these texels of four bytes.
fn texture(gpu: &Gpu, all: &Textures, object: usize, [width, height]: [u32; 2], format: u32, texel: impl Fn(u32, u32) -> u32) -> Arc<Tex> {
    let tex = all.of(object, &[3, 0, 0, 0, width, 0, height, 1 | 1 << 16, format, 1, 0, 0, 5, 0]).unwrap();
    fill(gpu, &tex.resource, [width, height], format, texel);
    tex
}

fn fill(gpu: &Gpu, into: &ID3D12Resource, [width, height]: [u32; 2], format: u32, texel: impl Fn(u32, u32) -> u32) {
    let pitch = (4 * width).next_multiple_of(256);
    let from = committed(&gpu.device, D3D12_HEAP_TYPE_UPLOAD, u64::from(pitch * height), D3D12_RESOURCE_FLAG_NONE);
    let place = |r: &ID3D12Resource, kind, what| D3D12_TEXTURE_COPY_LOCATION {
        // SAFETY: a borrowed pointer nobody releases.
        pResource: unsafe { std::mem::transmute_copy(r) },
        Type: kind,
        Anonymous: what,
    };
    // SAFETY: rows inside the buffer, a copy of all of them, run before the buffer goes.
    unsafe {
        let mut p = std::ptr::null_mut();
        from.Map(0, None, Some(&mut p)).unwrap();
        for y in 0..height {
            for x in 0..width {
                p.cast::<u8>().add((pitch * y + 4 * x) as usize).cast::<u32>().write(texel(x, y));
            }
        }
        let rows = D3D12_PLACED_SUBRESOURCE_FOOTPRINT {
            Offset: 0,
            Footprint: D3D12_SUBRESOURCE_FOOTPRINT { Format: DXGI_FORMAT(format as i32), Width: width, Height: height, Depth: 1, RowPitch: pitch },
        };
        let to = place(into, D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX, D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: 0 });
        let of = place(&from, D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT, D3D12_TEXTURE_COPY_LOCATION_0 { PlacedFootprint: rows });
        // (A texture of ours, which rests at home.)
        gpu.run(|l| {
            super::super::layouts::fill_at_home(l, into, |l| l.CopyTextureRegion(&to, 0, 0, 0, &of, None));
        });
    }
}

/// Panels over pictures of 16 x 8, new ones with every fourth picture; none over others. (Pixels are drawn four at a time: the first one's edges go
/// through such fours.)
fn panels(size: [u32; 2]) -> Vec<Arc<Pane>> {
    static ASKED: Mutex<(u32, Vec<Arc<Pane>>)> = Mutex::new((0, Vec::new()));
    if size != [16, 8] {
        return Vec::new();
    }
    let (n, now) = &mut *lock(&ASKED);
    if n.is_multiple_of(4) {
        *now = vec![Arc::new(panel([3, 1], [5, 3], *n)), Arc::new(panel([12, 6], [8, 8], *n))];
    }
    *n += 1;
    // (The first two pictures have none.)
    if *n > 2 { now.clone() } else { Vec::new() }
}

/// A panel whose texels cover nothing, half, all.
fn panel(at: [u32; 2], size: [u32; 2], n: u32) -> Pane {
    let texels = (0..size[0] * size[1]).map(|i| [0, 0x8020_4060, 0xff00_0000 | (n & 63) << 18 | i][i as usize % 3]).collect();
    Pane { at, size, texels }
}

fn plane(object: &usize, colours: u32) -> Plane {
    Plane { token: 0, count: 1, resources: object, part: [0; 2], colours, rest: [0; 7] }
}

fn at(s: &Shot, x: u32, y: u32) -> u32 {
    let i = s.pitch * y as usize + 4 * x as usize;
    u32::from_le_bytes(s.rows[i..i + 4].try_into().unwrap())
}

/// Colours eight bits each, red first.
fn eight(c: u32) -> [i32; 3] {
    [c & 255, c >> 8 & 255, c >> 16 & 255].map(|c| c as i32)
}

fn ten(c: u32) -> [i32; 3] {
    [c & 1023, c >> 10 & 1023, c >> 20 & 1023].map(|c| c as i32)
}

fn near(a: [i32; 3], b: [i32; 3], by: i32) -> bool {
    a.iter().zip(b).all(|(a, b)| (a - b).abs() <= by)
}

#[test]
fn the_window_shows_the_picture_and_the_interface_over_it() {
    let Some(gpu) = Gpu::get() else { return };
    let textures = Arc::new(Textures::new(&gpu.device).unwrap());
    let every = Every::default();
    let screen = Screen::new(&gpu.device, gpu.queue.clone(), textures.clone(), Box::new(every.clone()), hidden, panels).unwrap();
    // (The present draws on the queue itself: what fills the textures has to be there first, as the engine's lists are.)
    let (scene, over, large, unknown) = (0x100usize, 0x200usize, 0x300usize, 0x400usize);
    let picture = |x: u32, y: u32| 0xff00_0000 | x * 15 | y * 30 << 8 | (x ^ y) * 9 << 16;
    // Nothing, half of a colour, all of one.
    let interface = |x: u32, _: u32| [0, 0x8000_4020, 0xff30_60c0, 0][x as usize % 4];
    let _held = [
        texture(&gpu, &textures, scene, [16, 8], 28, picture),
        texture(&gpu, &textures, over, [16, 8], 29, interface),
        texture(&gpu, &textures, large, [32, 24], 24, |x, y| 3 << 30 | x * 33 | y * 40 << 10 | 1023 << 20),
    ];
    // SAFETY: pictures of the test's, there for the calls.
    let show = |planes: &[Plane]| unsafe { screen.show(planes.len() as u32, planes.as_ptr()) };
    show(&[plane(&scene, 0), plane(&over, 0)]);
    show(&[plane(&scene, 0)]);
    show(&[plane(&large, 0)]);
    show(&[plane(&unknown, 0)]);
    show(&[]);
    let shots = lock(&every.0);
    let kinds: Vec<_> = shots.iter().map(|s| (s.size, s.format, s.white)).collect();
    let (eights, tens) = (DXGI_FORMAT_R8G8B8A8_UNORM, DXGI_FORMAT_R10G10B10A2_UNORM);
    assert_eq!(kinds, [([16, 8], eights, 0.0), ([16, 8], eights, 0.0), ([32, 24], tens, 0.0)], "{}", screen.line());
    for (x, y) in (0..16).flat_map(|x| (0..8).map(move |y| (x, y))) {
        let (under, i) = (eight(picture(x, y)), interface(x, y));
        let left = 1.0 - f64::from(i >> 24) / 255.0;
        let mut want = under;
        want.iter_mut().zip(eight(i)).for_each(|(u, i)| *u = (f64::from(*u) * left).round() as i32 + i);
        assert!(near(eight(at(&shots[0], x, y)), want, 1), "{x} {y}: {:x?} for {want:x?}", at(&shots[0], x, y));
        assert_eq!(at(&shots[1], x, y), picture(x, y), "{x} {y}");
    }
    assert_eq!(ten(at(&shots[2], 31, 23)), [31 * 33, 23 * 40, 1023]);
    // As a picture of eight bits a colour.
    let rows = plain(&shots[2]).unwrap();
    let i = shots[2].pitch * 23 + 4 * 31;
    assert_eq!(rows[i..i + 4], [255, (23.0 * 40.0 / 1023.0 * 255.0f64).round() as u8, 255, 255]);
    drop(shots);
    // Panels of ours lie over both, texel for texel, each picture with its own; what goes beyond the picture is not seen.
    for _ in 0..12 {
        show(&[plane(&scene, 0), plane(&over, 0)]);
    }
    let shots = lock(&every.0);
    for (i, shot) in shots.iter().enumerate().skip(3) {
        // (That many pictures of this size came before: two, and those of this loop.)
        let n = (i as u32 - 1) / 4 * 4;
        for (x, y) in (0..16).flat_map(|x| (0..8).map(move |y| (x, y))) {
            let mut want = eight(at(&shots[0], x, y));
            for (from, size) in [([3, 1], [5, 3]), ([12, 6], [8, 8])] {
                let Some([px, py]) = x.checked_sub(from[0]).zip(y.checked_sub(from[1])).map(|(x, y)| [x, y]).filter(|p| p[0] < size[0] && p[1] < size[1]) else { continue };
                let t = panel(from, size, n).texels[(py * size[0] + px) as usize];
                let left = 1.0 - f64::from(t >> 24) / 255.0;
                let over = [t >> 16 & 255, t >> 8 & 255, t & 255].map(|c| c as i32);
                want.iter_mut().zip(over).for_each(|(w, o)| *w = (f64::from(*w) * left).round() as i32 + o);
            }
            assert!(near(eight(at(shot, x, y)), want, 1), "picture {i}, {x} {y}: {:x} for {want:x?}", at(shot, x, y));
        }
    }
    let sheets = lock(&screen.0).sheets.len();
    assert!(sheets <= 2 * IN_THE_AIR, "{sheets} sheets");
    let line = screen.line();
    assert!(line.contains("15 frames shown, 13 with something laid over") && line.contains("16x8 of format 28"), "{line}");
    assert!(line.contains("nothing was drawn into its picture\": 1"), "{line}");
    let said = gpu.complaints();
    assert!(said.is_empty(), "{}", said.join(" | "));
}

/// The numbers of the shader once more, one colour at a time.
fn without_tint(c: [i32; 3]) -> [i32; 3] {
    let e = c.map(|c| f64::from(c) / 255.0);
    let grey = |l: [f64; 3]| 0.2126 * l[0] + 0.7152 * l[1] + 0.0722 * l[2];
    let l = e.map(|e| if e > 0.04045 { ((e + 0.055) / 1.055).powf(2.4) } else { e / 12.92 });
    let kept = 1.0 - 0.7 * ((grey(l).powf(1.0 / 2.2) - 0.6) / 0.4).clamp(0.0, 1.0);
    let l = [0.77831, 1.024142, 1.413641].iter().zip(l).map(|(g, l)| l * (1.0 + (g - 1.0) * kept)).collect::<Vec<_>>();
    let (most, least) = (l.iter().copied().fold(0.0, f64::max), l.iter().copied().fold(1e9, f64::min));
    let (g, more) = (grey([l[0], l[1], l[2]]), 1.0 + 0.35 * (1.0 - (most - least) / most.max(1e-6)));
    [0, 1, 2].map(|k| {
        let l = (g + (l[k] - g) * more).clamp(0.0, 1.0);
        let e: f64 = if l > 0.0031308 { 1.055 * l.powf(1.0 / 2.4) - 0.055 } else { l * 12.92 };
        let (a, b) = (e.powf(1.12), (1.0 - e).max(0.0).powf(1.12));
        (a / (a + b) * 255.0).round() as i32
    })
}

#[test]
fn the_filter_takes_the_tint_out_of_the_picture_and_leaves_the_interface() {
    let Some(gpu) = Gpu::get() else { return };
    let textures = Arc::new(Textures::new(&gpu.device).unwrap());
    let every = Every::default();
    let screen = Screen::new(&gpu.device, gpu.queue.clone(), textures.clone(), Box::new(every.clone()), hidden, |_| Vec::new()).unwrap();
    lock(&screen.0).filtered = || true;
    let (scene, over) = (0x100usize, 0x200usize);
    // Black, white, a warm asphalt, and many more.
    let picture = |x: u32, y: u32| 0xff00_0000 | [0, 0xff_ffff, 0x4b_5a_69][(x as usize).min(2)] ^ if x > 2 { x * 13 | y * 31 << 8 | (x + y) * 10 << 16 } else { 0 };
    let interface = |x: u32, _: u32| if x == 15 { 0xff30_60c0 } else { 0 };
    let _held = [texture(&gpu, &textures, scene, [16, 8], 28, picture), texture(&gpu, &textures, over, [16, 8], 28, interface)];
    let planes = [plane(&scene, 0), plane(&over, 0)];
    // SAFETY: pictures of the test's, there for the call.
    unsafe { screen.show(2, planes.as_ptr()) };
    let shots = lock(&every.0);
    for (x, y) in (0..16).flat_map(|x| (0..8).map(move |y| (x, y))) {
        let want = if x == 15 { eight(interface(x, y)) } else { without_tint(eight(picture(x, y))) };
        assert!(near(eight(at(&shots[0], x, y)), want, 1), "{x} {y}: {:x?} for {want:x?}", eight(at(&shots[0], x, y)));
    }
    // The asphalt was redder than blue, and is not any more to speak of.
    let [r, _, b] = eight(at(&shots[0], 2, 0));
    assert!((r - b).abs() < 12, "{r} {b}");
    let said = gpu.complaints();
    assert!(said.is_empty(), "{}", said.join(" | "));
}

#[test]
fn presents_go_round_with_few_lists_and_let_go_of_what_they_showed() {
    let Some(gpu) = Gpu::get() else { return };
    let textures = Arc::new(Textures::new(&gpu.device).unwrap());
    let screen = Screen::new(&gpu.device, gpu.queue.clone(), textures.clone(), Box::new(Never), hidden, |_| Vec::new()).unwrap();
    let (first, second) = (0x100usize, 0x200usize);
    let one = texture(&gpu, &textures, first, [64, 32], 28, |x, y| x * y);
    let two = texture(&gpu, &textures, second, [64, 32], 28, |x, _| x);
    let before = (Arc::strong_count(&one), Arc::strong_count(&two));
    // SAFETY: as above.
    let show = |object: &usize| unsafe { screen.show(1, &raw const *Box::leak(Box::new(plane(object, 0)))) };
    show(&first);
    assert_eq!(Arc::strong_count(&one), before.0 + 1, "the list still reads it, as far as anybody knows");
    for _ in 0..4 * IN_THE_AIR {
        show(&second);
    }
    let s = &mut *lock(&screen.0);
    assert!(s.air.all.len() <= IN_THE_AIR && s.shown == 4 * IN_THE_AIR as u64 + 1, "{} lists, {:?}", s.air.all.len(), s.whys);
    s.air.settle(&s.queue).unwrap();
    assert!(Arc::strong_count(&two) <= before.1 + IN_THE_AIR);
    assert_eq!(Arc::strong_count(&one), before.0, "its list ran, and was used again");
    let said = gpu.complaints();
    assert!(said.is_empty(), "{}", said.join(" | "));
}

/// On a screen in HDR: the engine's picture is made for it, the interface is not.
#[test]
fn an_interface_for_an_ordinary_screen_is_brought_to_a_bright_one() {
    let Some(gpu) = Gpu::get() else { return };
    const SIZE: [u32; 2] = [16, 4];
    const FORMAT: DXGI_FORMAT = DXGI_FORMAT_R10G10B10A2_UNORM;
    let textures = Textures::new(&gpu.device).unwrap();
    let scene = |x: u32, y: u32| 3 << 30 | x * 60 | y * 200 << 10 | 700 << 20;
    // White, grey, colours; one that covers half of what is under it, one that is not there.
    let colours = [0xffff_ffffu32, 0xff80_8080, 0xff10_90e0, 0xffff_0000, 0x8040_2010, 0];
    let under = texture(&gpu, &textures, 0x100, SIZE, 24, scene);
    let over = texture(&gpu, &textures, 0x200, SIZE, 28, |x, _| *colours.get(x as usize).unwrap_or(&0));
    let mut pass = Pass::new(&gpu.device).unwrap();
    // SAFETY: a target of the test's with its view; lists run before anything goes.
    let mut drawn = |white: f32, under: &Tex, bright: bool, over: Option<&Tex>| unsafe {
        let desc = D3D12_RESOURCE_DESC1 {
            Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
            Width: SIZE[0].into(),
            Height: SIZE[1],
            DepthOrArraySize: 1,
            MipLevels: 1,
            Format: FORMAT,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Flags: D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET,
            ..Default::default()
        };
        let device: ID3D12Device10 = gpu.device.cast().unwrap();
        let mut target: Option<ID3D12Resource> = None;
        let heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() };
        device
            .CreateCommittedResource3(&heap, D3D12_HEAP_FLAG_NONE, &desc, D3D12_BARRIER_LAYOUT_RENDER_TARGET, None, None, None, &mut target)
            .unwrap();
        let target = target.unwrap();
        let views = D3D12_DESCRIPTOR_HEAP_DESC { Type: D3D12_DESCRIPTOR_HEAP_TYPE_RTV, NumDescriptors: 1, ..Default::default() };
        let views: ID3D12DescriptorHeap = gpu.device.CreateDescriptorHeap(&views).unwrap();
        let view = views.GetCPUDescriptorHandleForHeapStart();
        gpu.device.CreateRenderTargetView(&target, None, view);
        let mut read = None;
        gpu.run(|l| {
            let part = |t: &'static ID3D12Resource, format: u32, bright| Part { texture: t, format: DXGI_FORMAT(format as i32), bright };
            // (They outlive the call.)
            let lent = |t: &Tex| std::mem::transmute::<&ID3D12Resource, &'static ID3D12Resource>(&t.resource);
            let laid = Laid { under: part(lent(under), under.format, bright), over: over.map(|o| part(lent(o), o.format, false)), white, filtered: false };
            pass.draw(&gpu.device, l, 0, view, SIZE, FORMAT, &laid).unwrap();
            barrier(l, &target, Use::Target, Use::CopiedFrom);
            read = Some(read_back(&gpu.device, l, &target).unwrap());
        });
        let (bytes, rows) = read.unwrap();
        Shot { size: SIZE, format: FORMAT, pitch: rows.RowPitch as usize, rows: mapped(&bytes).unwrap(), white }
    };
    // 100 nits are 0.50808 of the scale, in every colour: 519.8 of 1023, and an RX 6800 writes 519.
    let shot = drawn(100.0, &under, true, Some(&over));
    let white = ten(at(&shot, 0, 0));
    assert!(white.iter().all(|c| (519..=520).contains(c)), "white: {white:?}");
    // Seen as an ordinary screen shows it, the interface has its own colours again, and the picture is as it was where nothing covers it.
    let seen = plain(&shot).unwrap();
    for (x, c) in colours.iter().enumerate().take(4) {
        let there = u32::from_le_bytes(seen[4 * x..4 * x + 4].try_into().unwrap());
        assert!(near(eight(there), eight(*c), 2), "{x}: {there:x} for {c:x}");
    }
    for y in 0..4 {
        assert_eq!(at(&shot, 5, y) & 0x3fff_ffff, scene(5, y) & 0x3fff_ffff);
        assert_eq!(at(&shot, 15, y) & 0x3fff_ffff, scene(15, y) & 0x3fff_ffff);
    }
    // Half a colour over half of what is under it: what it would be alone, as much of it as covers.
    let nits = |c: f64| {
        let p = (c / 10000.0).powf(0.1593017578125);
        ((0.8359375 + 18.8515625 * p) / (1.0 + 18.6875 * p)).powf(78.84375)
    };
    let covers = 128.0 / 255.0;
    let l = [0x10, 0x20, 0x40].map(|c| (f64::from(c) / 128.0).powf(2.2));
    let wide = [[0.6274039, 0.3292830, 0.0433131], [0.0690973, 0.9195404, 0.0113623], [0.0163914, 0.0880133, 0.8955953]]
        .map(|m| m.iter().zip(l).map(|(m, l)| m * l).sum::<f64>());
    let under_it = ten(scene(4, 2));
    let want: [i32; 3] =
        std::array::from_fn(|i| (nits(wide[i] * 100.0) * covers * 1023.0 + f64::from(under_it[i]) * (1.0 - covers)).round() as i32);
    assert!(near(ten(at(&shot, 4, 2)), want, 2), "{:?} for {want:?}", ten(at(&shot, 4, 2)));
    // A picture that is not made for such a screen (its menus while it starts) is brought there as well.
    let shot = drawn(100.0, &over, false, None);
    let white = ten(at(&shot, 0, 0));
    assert!(white.iter().all(|c| (519..=520).contains(c)), "white: {white:?}");
    // And on an ordinary screen nothing is done to anything.
    let shot = drawn(0.0, &under, false, None);
    assert_eq!(at(&shot, 7, 3), scene(7, 3));
    let said = gpu.complaints();
    assert!(said.is_empty(), "{}", said.join(" | "));
}

/// When DXGI's own chains were presented, Intel's inner one among them: its calls are watched where all chains have them.
mod presents {
    use std::ffi::c_void;
    use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
    use std::time::Instant;

    use windows::Win32::System::Memory::{PAGE_PROTECTION_FLAGS, PAGE_READWRITE, VirtualProtect};

    use super::*;

    static BEFORE: [AtomicUsize; 2] = [const { AtomicUsize::new(0) }; 2];
    static WHEN: Mutex<Vec<Instant>> = Mutex::new(Vec::new());
    /// `IDXGISwapChain::Present` and `IDXGISwapChain1::Present1`.
    const PLACES: [usize; 2] = [8, 22];

    unsafe extern "system" fn present(this: *mut c_void, interval: u32, flags: u32) -> i32 {
        lock(&WHEN).push(Instant::now());
        // SAFETY: what stood in this place, which is this function's type.
        let before: unsafe extern "system" fn(*mut c_void, u32, u32) -> i32 = unsafe { std::mem::transmute(BEFORE[0].load(Relaxed)) };
        unsafe { before(this, interval, flags) }
    }

    unsafe extern "system" fn present1(this: *mut c_void, interval: u32, flags: u32, more: *const c_void) -> i32 {
        lock(&WHEN).push(Instant::now());
        // SAFETY: as above.
        let before: unsafe extern "system" fn(*mut c_void, u32, u32, *const c_void) -> i32 = unsafe { std::mem::transmute(BEFORE[1].load(Relaxed)) };
        unsafe { before(this, interval, flags, more) }
    }

    fn put(chain: &IDXGISwapChain3, place: usize, what: usize) -> usize {
        // SAFETY: a live object's table, whose page can be written for as long as this takes.
        unsafe {
            let slot = (*chain.as_raw().cast::<*mut usize>()).add(place);
            let mut was = PAGE_PROTECTION_FLAGS(0);
            VirtualProtect(slot.cast(), 8, PAGE_READWRITE, &mut was).unwrap();
            let before = slot.replace(what);
            VirtualProtect(slot.cast(), 8, was, &mut was).unwrap();
            before
        }
    }

    /// What `f` does, and the milliseconds from each present to the next.
    pub(super) fn during(of: &IDXGISwapChain3, f: impl FnOnce()) -> Vec<f64> {
        lock(&WHEN).clear();
        for (i, ours) in [present as *const () as usize, present1 as *const () as usize].into_iter().enumerate() {
            // SAFETY: only the table is read.
            BEFORE[i].store(unsafe { *(*of.as_raw().cast::<*const usize>()).add(PLACES[i]) }, Relaxed);
            put(of, PLACES[i], ours);
        }
        f();
        for (i, before) in BEFORE.iter().enumerate() {
            put(of, PLACES[i], before.load(Relaxed));
        }
        lock(&WHEN).windows(2).map(|w| (w[1] - w[0]).as_secs_f64() * 1000.0).collect()
    }
}

/// With `HUSTLER_XESS=<the folder of Intel's libraries>`: its chain, told of frames, shows two pictures for each, and not both at once. The card has
/// 20 ms of work for each frame on the engine's queue here, and gets the next one's before it is through, as in the game.
#[test]
fn intels_chain_shows_a_picture_between_two() {
    use super::super::fidelityfx::Eye;
    let (Some(_), Some(gpu)) = (std::env::var_os("HUSTLER_XESS"), Gpu::get()) else { return };
    const SIZE: [u32; 2] = [1280, 720];
    const LOAD: u64 = 256 << 20;
    const FRAMES: usize = 90;
    let format = DXGI_FORMAT_R8G8B8A8_UNORM;
    let (Some(window), Some(other)) = (hidden(SIZE), hidden(SIZE)) else { return };
    let ours = |format| Drawn::new(&gpu.device, SIZE, format).unwrap();
    let (depth, motion) = (ours(DXGI_FORMAT_R32_FLOAT), ours(DXGI_FORMAT_R16G16_FLOAT));
    let copies = Arc::new(between::Copies::of(depth.texture.clone(), motion.texture.clone()));
    let eye = Eye { at: [0.0; 3], up: [0.0, 1.0, 0.0], right: [1.0, 0.0, 0.0], forward: [0.0, 0.0, -1.0] };
    let inputs = between::Inputs {
        copies,
        flags: 1 << 3,
        largest: SIZE,
        render: SIZE,
        jitter: [0.0; 2],
        motion_scale: [1.0; 2],
        frame_ms: 20.0,
        near_far: [1000.0, 0.1],
        angle: 0.9,
        aspect: 16.0 / 9.0,
        anew: false,
        eye: Some(eye),
    };
    let of = |heap| committed(&gpu.device, heap, LOAD, D3D12_RESOURCE_FLAG_NONE);
    let (from, to) = (of(D3D12_HEAP_TYPE_DEFAULT), of(D3D12_HEAP_TYPE_DEFAULT));
    // SAFETY: an open list, buffers that outlive it.
    let load = |list: &ID3D12GraphicsCommandList7, times: u32| (0..times).for_each(|_| unsafe { list.CopyBufferRegion(&to, 0, &from, 0, LOAD) });
    gpu.run(|l| load(l, 1));
    let since = Instant::now();
    gpu.run(|l| load(l, 20));
    let times = (20.0 * 0.020 / since.elapsed().as_secs_f64()).ceil() as u32;
    let mut engine = Air::new(&gpu.device, D3D12_COMMAND_LIST_TYPE_DIRECT).unwrap();
    let plain = Chain::new(&gpu.device, &gpu.queue, other, SIZE, format, None).unwrap();
    let mut sets: Vec<Arc<paced::Set>> = Vec::new();
    let mut twice = 0;
    let gaps = presents::during(&plain.swap, || {
        // (Its presents are seen behind the wait for their time, which the first such chain puts before what it finds.)
        let paced = paced::Paced::new(&gpu.device, engine.fence.clone(), window, SIZE, format, Some(xess::kind(&inputs))).unwrap();
        for frame in 0..FRAMES as i32 {
            let free = sets.iter().find(|set| Arc::strong_count(set) == 1).cloned();
            let set = free.unwrap_or_else(|| {
                sets.push(Arc::new([ours(format), ours(format)]));
                sets.last().unwrap().clone()
            });
            let n = engine.open(&gpu.device).unwrap();
            let list = engine.all[n].list.clone();
            load(&list, times);
            let bar = RECT { left: 100 + 8 * frame, top: 0, right: 200 + 8 * frame, bottom: SIZE[1] as i32 };
            // SAFETY: an open list, textures that outlive it.
            unsafe {
                for (of, colour) in [(&depth, [0.2, 0.0, 0.0, 0.0]), (&motion, [-8.0, 0.0, 0.0, 0.0])] {
                    barrier(&list, &of.texture, Use::Home, Use::Target);
                    list.ClearRenderTargetView(of.view, &colour, None);
                    barrier(&list, &of.texture, Use::Target, Use::Home);
                }
                for of in &*set {
                    barrier(&list, &of.texture, Use::Home, Use::Target);
                    list.ClearRenderTargetView(of.view, &[0.1, 0.1, 0.1, 1.0], None);
                    list.ClearRenderTargetView(of.view, &[0.9, 0.9, 0.9, 1.0], Some(&[bar]));
                    barrier(&list, &of.texture, Use::Target, Use::Home);
                }
            }
            engine.fly(n, &gpu.queue).unwrap();
            let step = std::time::Duration::from_millis(10);
            paced.give(paced::Frame { patches: None, set, both: false, made: engine.n, step, inputs: Some(inputs.clone()), input: None }).unwrap();
        }
        // (Until all are shown.)
        paced.change(SIZE, format).unwrap();
        twice = paced.generated();
    });
    // The window can have buffers of ours again.
    let after = Chain::new(&gpu.device, &gpu.queue, window, SIZE, format, None).unwrap();
    after.present().unwrap();
    plain.present().unwrap();
    gpu.run(|_| {});
    assert_eq!(gpu.complaints(), [""; 0]);
    // (The first few come while the library still makes what it needs.)
    let steps = &gaps[20..];
    let mean = steps.iter().sum::<f64>() / steps.len() as f64;
    let short = steps.iter().filter(|g| **g < mean / 5.0).count();
    let some = steps.iter().skip(40).take(12).map(|g| (g * 10.0).round() / 10.0).collect::<Vec<_>>();
    println!("{twice} generated for {FRAMES} frames; {mean:.1} ms from one to the next, {short} of {} far less; some: {some:?}", steps.len());
    assert!(twice as usize > FRAMES * 2 / 3 && gaps.len() > FRAMES * 3 / 2, "{twice} generated, {} shown", gaps.len() + 1);
    assert!(short * 20 < steps.len(), "{steps:?}");
}

/// With `HUSTLER_FSR=<the folder of AMD's libraries>`: the picture between two that is made on a queue of its own, beside the engine's next frame, is
/// the one the engine's queue makes, and has the interface over it as well.
#[test]
fn a_picture_made_beside_the_engines_frame_is_the_same() {
    use super::super::fidelityfx::{Eye, Library};
    let (Some(folder), Some(gpu)) = (std::env::var_os("HUSTLER_FSR").map(std::path::PathBuf::from), Gpu::get()) else { return };
    const SIZE: [u32; 2] = [960, 544];
    const STEP: u32 = 16;
    let format = DXGI_FORMAT_R8G8B8A8_UNORM;
    let library: &'static Library = Box::leak(Box::new(Library::load(&folder, &gpu.device).expect("the library").0));
    let ours = |format| Drawn::new(&gpu.device, SIZE, format).unwrap();
    let (depth, motion) = (ours(DXGI_FORMAT_R32_FLOAT), ours(DXGI_FORMAT_R16G16_FLOAT));
    gpu.run(|list| {
        // (Where a texel was before, in parts of the picture.)
        for (of, colour) in [(&depth, [0.25, 0.0, 0.0, 0.0]), (&motion, [-(STEP as f32) / SIZE[0] as f32, 0.0, 0.0, 0.0])] {
            // SAFETY: an open list, textures that outlive it.
            unsafe {
                barrier(list, &of.texture, Use::Home, Use::Target);
                list.ClearRenderTargetView(of.view, &colour, None);
                barrier(list, &of.texture, Use::Target, Use::Home);
            }
        }
    });
    let eye = Eye { at: [0.0; 3], up: [0.0, 1.0, 0.0], right: [1.0, 0.0, 0.0], forward: [0.0, 0.0, -1.0] };
    let inputs = between::Inputs {
        copies: Arc::new(between::Copies::of(depth.texture.clone(), motion.texture.clone())),
        flags: 1 << 3,
        largest: SIZE,
        render: SIZE,
        jitter: [0.0; 2],
        motion_scale: SIZE.map(|n| n as f32),
        frame_ms: 16.7,
        near_far: [1000.0, 0.1],
        angle: 0.9,
        aspect: SIZE[0] as f32 / SIZE[1] as f32,
        anew: false,
        eye: Some(eye),
    };
    // The generated picture of the sixth frame.
    let made = |beside: bool| {
        let textures = Arc::new(Textures::new(&gpu.device).unwrap());
        let screen = Screen::new(&gpu.device, gpu.queue.clone(), textures.clone(), Box::new(Never), hidden, |_| Vec::new()).unwrap();
        let mut state = lock(&screen.0);
        let window = hidden(SIZE).unwrap();
        let fence = state.air.fence.clone();
        let mut e = Evenly::new(&gpu.device, fence, window, SIZE, format, None, beside).unwrap();
        assert_eq!(e.beside.is_some(), beside);
        e.ready(&gpu.device, library, &inputs).unwrap();
        state.evenly = Some(e);
        for frame in 0..6 {
            let bar = |x: u32, _| if (x + 128 - STEP * frame) % 128 < 48 { 0xffe5_e5e5 } else { 0xff33_3333 };
            let picture = texture(&gpu, &textures, 0x1000 + frame as usize, SIZE, 28, bar);
            // The interface: a red field, and nothing around it.
            let field = |x, y| if x < 200 && y < 100 { 0xff00_00ff } else { 0 };
            let over = texture(&gpu, &textures, 0x2000 + frame as usize, SIZE, 28, field);
            state.show_evenly(Instant::now(), u64::from(frame), (SIZE, format), picture, Some((over, format, false)), Some(inputs.clone())).unwrap();
            assert!(!state.refused);
            // (Until both are shown: the next frame gets the same set.)
            std::thread::sleep(std::time::Duration::from_millis(80));
        }
        assert_eq!(state.generated, 5, "none for the first");
        state.settle().unwrap();
        let e = state.evenly.as_ref().unwrap();
        assert_eq!(e.sets.len(), 1);
        let mut read = None;
        // SAFETY: a picture of ours at home, a list that is waited for.
        gpu.run(|list| unsafe {
            barrier(list, &e.sets[0][0].texture, Use::Home, Use::CopiedFrom);
            read = Some(read_back(&gpu.device, list, &e.sets[0][0].texture).unwrap());
            barrier(list, &e.sets[0][0].texture, Use::CopiedFrom, Use::Home);
        });
        let (bytes, footprint) = read.unwrap();
        (mapped(&bytes).unwrap(), footprint.RowPitch as usize)
    };
    let ((plain, pitch), (beside, _)) = (made(false), made(true));
    let red = |rows: &[u8], x: usize, y: usize| [rows[pitch * y + 4 * x], rows[pitch * y + 4 * x + 1]];
    assert_eq!((red(&plain, 100, 50), red(&beside, 100, 50)), ([255, 0], [255, 0]), "the interface");
    // The bars are where they are half way: the last frame's begin at 80 and every 128 after that.
    let begins = |rows: &[u8]| (300..800).filter(|&x| red(rows, x - 1, 400)[0] < 128 && red(rows, x, 400)[0] >= 128).collect::<Vec<_>>();
    println!("the engine's queue: {:?}, beside it: {:?}", begins(&plain), begins(&beside));
    assert!(begins(&beside).iter().all(|x| (x % 128).abs_diff(72) <= 2) && begins(&beside).len() == 4, "{:?}", begins(&beside));
    let off = plain.iter().zip(&beside).map(|(a, b)| a.abs_diff(*b)).max();
    assert!(off <= Some(2), "they differ by {off:?}");
    assert_eq!(gpu.complaints(), [""; 0]);
}

/// What Intel's library is given, laid by a program on a queue for compute, is what the engine's queue would have drawn.
#[test]
fn pictures_laid_behind_the_engines_queue_are_those_it_would_draw() {
    let Some(gpu) = Gpu::get() else { return };
    let (device, size) = (&gpu.device, [100u32, 52]);
    for (format, title) in [(DXGI_FORMAT_R8G8B8A8_UNORM, 28u32), (DXGI_FORMAT_R10G10B10A2_UNORM, 24)] {
        if !layer::Layer::writes(device, format) {
            continue;
        }
        let all = Textures::new(device).unwrap();
        let picture = texture(&gpu, &all, 0x1000, size, title, |x, y| (x * 0x9e37 + y * 0x01f1_2345) ^ (y << 20 | x << 9));
        // The interface: half as large, its colours multiplied by how much they cover.
        let over = texture(&gpu, &all, 0x2000, [50, 26], 28, |x, y| if (x + y) % 5 == 0 { 0 } else { 0x8040_2010 + (x & 15) + ((y & 15) << 8) });
        let panes = [Arc::new(panel([3, 1], [41, 19], 3)), Arc::new(panel([80, 40], [32, 32], 9))]; // (The second goes past the edge.)
        let (mut sheets, mut pass) = (Vec::new(), Pass::new(device).unwrap());
        let laid_at: Vec<_> = panes.iter().map(|p| (p.clone(), Sheet::of(&mut sheets, device, p, 0).unwrap())).collect();
        for filtered in [false, true] {
            // SAFETY: descriptions of plain textures.
            let drawn = || {
                let texture = texture_of_ours(device, size, format, D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET | D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS).unwrap();
                let desc = D3D12_DESCRIPTOR_HEAP_DESC { Type: D3D12_DESCRIPTOR_HEAP_TYPE_RTV, NumDescriptors: 1, ..Default::default() };
                // SAFETY: plain creations, one view in a heap for one.
                unsafe {
                    let heap: ID3D12DescriptorHeap = device.CreateDescriptorHeap(&desc).unwrap();
                    let view = heap.GetCPUDescriptorHandleForHeapStart();
                    device.CreateRenderTargetView(&texture, None, view);
                    Drawn { texture, view, _heap: heap }
                }
            };
            let (theirs, ours) = ([drawn(), drawn()], [drawn(), drawn()]);
            gpu.run(|list| {
                for (i, to) in theirs.iter().enumerate() {
                    let part = |t: &'_ Arc<Tex>, format| (t.resource.clone(), format);
                    let (under, upper) = (part(&picture, format), part(&over, DXGI_FORMAT_R8G8B8A8_UNORM));
                    let laid = Laid {
                        under: Part { texture: &under.0, format: under.1, bright: false },
                        over: (i == 1).then_some(Part { texture: &upper.0, format: upper.1, bright: false }),
                        white: 0.0,
                        filtered,
                    };
                    // SAFETY: an open list; everything outlives it.
                    unsafe {
                        barrier(list, &to.texture, Use::Home, Use::Target);
                        pass.draw(device, list, i as u32, to.view, size, format, &laid).unwrap();
                        for (pane, at) in laid_at.iter().filter(|_| i == 1) {
                            pass.lay(device, list, format, pane, *at, 0.0).unwrap();
                        }
                        barrier(list, &to.texture, Use::Target, Use::Home);
                    }
                }
            });
            let mut layer = layer::Layer::new(device).unwrap();
            let engines = Air::new(device, D3D12_COMMAND_LIST_TYPE_DIRECT).unwrap();
            let wants = layer::Wants { under: (&picture, format), over: Some((&over, DXGI_FORMAT_R8G8B8A8_UNORM)), filtered, panes: &laid_at };
            layer.make(device, &engines, &ours, size, format, Some(&wants)).unwrap();
            layer.air.wait(layer.air.n).unwrap();
            let read = |of: &ID3D12Resource| {
                let mut got = None;
                gpu.run(|list| {
                    // SAFETY: an open list, a texture that outlives it.
                    unsafe {
                        barrier(list, of, Use::Home, Use::CopiedFrom);
                        got = Some(read_back(device, list, of).unwrap());
                        barrier(list, of, Use::CopiedFrom, Use::Home);
                    }
                });
                let (bytes, footprint) = got.unwrap();
                let bytes = mapped(&bytes).unwrap();
                let texel = |x: u32, y: u32| u32::from_le_bytes(*bytes[(y * footprint.RowPitch + 4 * x) as usize..].first_chunk().unwrap());
                (0..size[1]).flat_map(|y| (0..size[0]).map(move |x| (x, y))).map(|(x, y)| texel(x, y)).collect::<Vec<_>>()
            };
            for (i, what) in ["without the interface", "with it"].into_iter().enumerate() {
                let (a, b) = (read(&theirs[i].texture), read(&ours[i].texture));
                assert!(a.iter().any(|&t| t != a[0]), "there is something in it");
                let split = |c: u32| if title == 28 { eight(c) } else { ten(c) };
                // (The blending of the card's rounds by its own rule, and the panels are blended by a program here.)
                let by = i32::from(i == 1 || filtered);
                let wrong = a.iter().zip(&b).filter(|(a, b)| !near(split(**a), split(**b), by)).count();
                let first = a.iter().zip(&b).position(|(a, b)| !near(split(*a), split(*b), by)).map(|n| (n as u32 % size[0], n as u32 / size[0], a[n], b[n]));
                assert_eq!(wrong, 0, "{format:?} {what}, filtered {filtered}: {first:x?}");
            }
        }
    }
    let said = gpu.complaints();
    assert!(said.is_empty(), "{}", said.join(" | "));
}

/// A picture put together from the one without our panels and the panels' places in another is the one with them drawn whole.
#[test]
fn a_picture_with_patches_is_the_whole_one() {
    let Some(gpu) = Gpu::get() else { return };
    let (device, size, format) = (&gpu.device, [100u32, 52], DXGI_FORMAT_R8G8B8A8_UNORM);
    let all = Textures::new(device).unwrap();
    let picture = texture(&gpu, &all, 0x1000, size, 28, |x, y| (x * 0x9e37 + y * 0x01f1_2345) ^ (y << 20 | x << 9));
    let panes = [Arc::new(panel([3, 1], [41, 19], 3)), Arc::new(panel([80, 40], [32, 32], 9)), Arc::new(panel([100, 0], [4, 4], 1))];
    let parts: Vec<_> = panes.iter().filter_map(|p| patch(p, size)).collect();
    assert_eq!(parts.len(), 2, "one lies beside the picture");
    let (mut sheets, mut pass) = (Vec::new(), Pass::new(device).unwrap());
    let at: Vec<_> = panes.iter().map(|p| Sheet::of(&mut sheets, device, p, 0).unwrap()).collect();
    let [bare, whole, places, shown] = [0; 4].map(|_| Drawn::new(device, size, format).unwrap());
    gpu.run(|list| {
        // (What was there before must not show.)
        // SAFETY: an open list; everything outlives it.
        unsafe {
            barrier(list, &places.texture, Use::Home, Use::Target);
            list.ClearRenderTargetView(places.view, &[1.0, 0.0, 1.0, 1.0], None);
            barrier(list, &places.texture, Use::Target, Use::Home);
            let rooms = [super::whole(size)];
            for (n, (to, rooms, with)) in (0..).zip([(&bare, &rooms[..], false), (&whole, &rooms[..], true), (&places, &parts[..], true)]) {
                barrier(list, &to.texture, Use::Home, Use::Target);
                for room in rooms {
                    let laid = Laid { under: Part { texture: &picture.resource, format, bright: false }, over: None, white: 0.0, filtered: false };
                    pass.draw_in(device, list, n, to.view, (size, *room), format, &laid).unwrap();
                }
                for (pane, at) in panes.iter().zip(&at).filter(|_| with) {
                    pass.lay(device, list, format, pane, *at, 0.0).unwrap();
                }
                barrier(list, &to.texture, Use::Target, Use::Home);
            }
            paced::patched(list, &shown.texture, &bare.texture, &places.texture, &parts);
        }
    });
    let read = |of: &ID3D12Resource| {
        let mut got = None;
        gpu.run(|list| {
            // SAFETY: an open list, a texture that outlives it.
            unsafe {
                barrier(list, of, Use::Home, Use::CopiedFrom);
                got = Some(read_back(device, list, of).unwrap());
                barrier(list, of, Use::CopiedFrom, Use::Home);
            }
        });
        let (bytes, footprint) = got.unwrap();
        let bytes = mapped(&bytes).unwrap();
        (0..size[1]).flat_map(|y| bytes[(y * footprint.RowPitch) as usize..][..4 * size[0] as usize].to_vec()).collect::<Vec<u8>>()
    };
    let (want, got) = (read(&whole.texture), read(&shown.texture));
    assert!(want != read(&bare.texture), "the panels show");
    assert!(want == got, "first at byte {:?}", want.iter().zip(&got).position(|(a, b)| a != b));
    let said = gpu.complaints();
    assert!(said.is_empty(), "{}", said.join(" | "));
}
