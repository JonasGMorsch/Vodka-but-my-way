//! Both upscalers on the card, off the game: a picture that is known at every point, thin wires in it, is drawn small, shaken as the engine shakes it, and
//! made larger by each; what comes out is held against the picture as it is at the full size. So a sign that is wrong in what one of them is told shows.
//! `HUSTLER_FSR` and `LARP_XESS_PATH`: the folders of the libraries. `HUSTLER_PICTURES=<folder>`: what came out, as half floats.
use std::path::PathBuf;
use std::time::{Duration, Instant};

use super::super::super::intel_upscaler;
use super::*;
use super::passes::whole;

const DRAWN: [u32; 2] = [960, 540];
const SHOWN: [u32; 2] = [1920, 1080];
const FRAMES: usize = 48;
/// Pixels of the output the picture moves by with each frame.
const MOVES: f32 = 5.0;

/// The picture at a point of the output, in frame `n`.
fn at(x: f32, y: f32, n: usize) -> f32 {
    let u = x - MOVES * n as f32;
    let soft = 0.35 + 0.2 * (u * 0.013).sin() * (y * 0.021).cos();
    // Wires of about a pixel and a half, at slopes of their own.
    let wire = |slope: f32, apart: f32| {
        let across = ((u + slope * y) / (1.0 + slope * slope).sqrt()).rem_euclid(apart) - apart / 2.0;
        (1.25 - across.abs()).clamp(0.0, 1.0)
    };
    (soft + 0.55 * wire(0.31, 23.0).max(wire(-1.7, 41.0))).min(1.0)
}

fn half(v: f32) -> u16 {
    let (sign, v) = (if v < 0.0 { 0x8000 } else { 0 }, v.abs());
    if v <= 6.2e-5 { sign } else { sign | ((v.to_bits() - 0x3800_0000) >> 13) as u16 }
}

fn wide(h: u16) -> f32 {
    if h & 0x7FFF == 0 { 0.0 } else { f32::from_bits((u32::from(h & 0x7FFF) << 13) + 0x3800_0000) }
}

/// How far `picture` is from the known one, in decibels (more is nearer), away from the edges.
fn nearness(picture: &[u8], n: usize) -> f64 {
    let row = (SHOWN[0] as usize * 8).next_multiple_of(256);
    let (mut sum, mut many) = (0.0f64, 0u32);
    for y in 100..SHOWN[1] as usize - 100 {
        for x in 200..SHOWN[0] as usize - 200 {
            let p = y * row + x * 8;
            let is = wide(u16::from_le_bytes([picture[p], picture[p + 1]]));
            sum += f64::from(is - at(x as f32 + 0.5, y as f32 + 0.5, n)).powi(2);
            many += 1;
        }
    }
    -10.0 * (sum / f64::from(many)).log10()
}

fn memory(gpu: &Gpu) -> u64 {
    use windows::Win32::Graphics::Dxgi::*;
    // SAFETY: plain questions.
    unsafe {
        let factory: IDXGIFactory4 = CreateDXGIFactory1().unwrap();
        let adapter: IDXGIAdapter3 = factory.EnumAdapterByLuid(gpu.device.GetAdapterLuid()).unwrap();
        let mut says = DXGI_QUERY_VIDEO_MEMORY_INFO::default();
        adapter.QueryVideoMemoryInfo(0, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, &mut says).unwrap();
        says.CurrentUsage
    }
}

struct Shown {
    gpu: Gpu,
    given: [ID3D12Resource; 3],
    output: ID3D12Resource,
    upscaler: Upscaler,
}

impl Shown {
    fn frame(&mut self, n: usize, shaken: [f32; 2], reset: bool) {
        let textures = [Some(self.given[0].clone()), Some(self.given[1].clone()), Some(self.given[2].clone()), None, None, None, Some(self.output.clone())];
        let engines = Dispatch {
            header: Header::of(DISPATCH), list: std::ptr::null_mut(), textures: [Resource::NONE; TEXTURES],
            jitter: shaken, motion_scale: DRAWN.map(|n| n as f32), render: DRAWN, output: SHOWN,
            sharpen: 0, sharpness: 0.0, frame_ms: 33.3, pre_exposure: 1.0, reset: reset.into(),
            near_far: [10000.0, 0.15], angle: 0.56, metres: 1.0, flags: 0,
        };
        let upscaler = &mut self.upscaler;
        // SAFETY: textures that are there until the list has run.
        self.gpu.run(|list| assert_eq!(unsafe { upscaler.record(&engines, list, &textures, 0.0) }, DONE, "frame {n}"));
    }
}

#[test]
#[ignore = "needs both libraries and the card"]
fn intels_upscaler_is_told_the_same_as_amds() {
    let (Some(folder), true, Some(gpu)) = (std::env::var_os("HUSTLER_FSR").map(PathBuf::from), std::env::var_os("LARP_XESS_PATH").is_some(), Gpu::get()) else { return };
    let (library, _) = Library::load(&folder, &gpu.device).expect("the library");
    let library: &'static Library = Box::leak(Box::new(library));
    // (As the engine: bright pictures, depth from far to near.)
    let engines = Create { header: Header::of(CREATE), flags: 0x29, render: DRAWN, output: SHOWN, message: None };
    // SAFETY: a description that is there for the call.
    let upscaler = unsafe { Upscaler::new(library, &gpu.device, (&raw const engines).cast()) }.expect("an upscaler");
    let formats = [DXGI_FORMAT_R16G16B16A16_FLOAT, DXGI_FORMAT_R32_FLOAT, DXGI_FORMAT_R16G16_FLOAT];
    let target = D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET;
    let given = formats.map(|f| texture(&gpu.device, DRAWN, f, target));
    let output = texture(&gpu.device, SHOWN, formats[0], target | D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS);
    let mut s = Shown { gpu, given, output, upscaler };
    let pixels = (DRAWN[0] * DRAWN[1]) as usize;
    put(&s.gpu, &s.given[1], DRAWN, formats[1], 4, &0.01f32.to_le_bytes().repeat(pixels));
    let across = [half(-MOVES / SHOWN[0] as f32).to_le_bytes(), [0; 2]].concat();
    put(&s.gpu, &s.given[2], DRAWN, formats[2], 4, &across.repeat(pixels));
    let halton = |mut i: usize, b: usize| {
        let (mut f, mut r) = (1.0, 0.0);
        while i > 0 {
            f /= b as f32;
            r += f * (i % b) as f32;
            i /= b;
        }
        r - 0.5
    };

    // Intel's is made while AMD's goes on.
    let before = memory(&s.gpu);
    let mut plain = Vec::new();
    for n in 0..60 {
        let began = Instant::now();
        s.frame(n, [0.0; 2], n == 0);
        plain.push(began.elapsed());
    }
    plain.sort();
    intel_upscaler::want(true);
    let (began, mut worst, mut frames) = (Instant::now(), Duration::ZERO, 0);
    while !s.upscaler.by_intel {
        let one = Instant::now();
        s.frame(1, [0.0; 2], false);
        (worst, frames) = (worst.max(one.elapsed()), frames + 1);
        assert!(began.elapsed() < Duration::from_secs(60), "it never came");
    }
    println!("a frame of AMD's: {:?}, the longest of 60 {:?}; Intel's was there after {:?} and {frames} frames of AMD's, the longest {worst:?}; it has {} MiB of the card's", plain[30], plain[59], began.elapsed(), (memory(&s.gpu).saturating_sub(before)) >> 20);

    let mut found = Vec::new();
    for (sign, intels) in [(1.0f32, false), (1.0, true), (-1.0, false), (-1.0, true)] {
        intel_upscaler::want(intels);
        for n in 0..FRAMES {
            let shaken = [halton(n % 32 + 1, 2), halton(n % 32 + 1, 3)];
            let rows: Vec<u8> = std::thread::scope(|t| {
                let parts: Vec<_> = (0..20u32).map(|k| t.spawn(move || {
                    let mut out = Vec::with_capacity(pixels * 8 / 20);
                    for y in DRAWN[1] / 20 * k..DRAWN[1] / 20 * (k + 1) {
                        for x in 0..DRAWN[0] {
                            let c = half(at((x as f32 + 0.5 + sign * shaken[0]) * 2.0, (y as f32 + 0.5 + sign * shaken[1]) * 2.0, n)).to_le_bytes();
                            out.extend([c, c, c, half(1.0).to_le_bytes()].concat());
                        }
                    }
                    out
                })).collect();
                parts.into_iter().flat_map(|p| p.join().unwrap()).collect()
            });
            put(&s.gpu, &s.given[0], DRAWN, formats[0], 8, &rows);
            s.frame(n, shaken, n == 0);
            assert_eq!(s.upscaler.by_intel, intels, "frame {n}");
        }
        let picture = whole(&s.gpu, &s.output, SHOWN);
        let near = nearness(&picture, FRAMES - 1);
        println!("shaken {sign:+}, {}: {near:.2} dB", if intels { "Intel's" } else { "AMD's" });
        if let Some(folder) = std::env::var_os("HUSTLER_PICTURES") {
            std::fs::write(PathBuf::from(folder).join(format!("{}{}.half", if intels { "xess" } else { "fsr" }, if sign > 0.0 { "+" } else { "-" })), &picture).unwrap();
        }
        found.push(near);
    }

    intel_upscaler::want(false);
    let has = memory(&s.gpu);
    s.upscaler.intels = None;
    let (began, mut worst) = (Instant::now(), Duration::ZERO);
    let mut least = has;
    while began.elapsed() < Duration::from_secs(3) {
        let one = Instant::now();
        s.frame(1, [0.0; 2], false);
        worst = worst.max(one.elapsed());
        least = least.min(memory(&s.gpu));
    }
    println!("given back {} MiB; the longest frame of AMD's meanwhile {worst:?}", (has - least) >> 20);
    let [amds, intels, amds_other, intels_other] = found[..] else { unreachable!() };
    assert_eq!(amds > amds_other, intels > intels_other, "one of them takes the engine's shaking the wrong way round");
    assert!((intels.max(intels_other) - amds.max(amds_other)).abs() < 6.0, "one of them is far from the picture");
}
