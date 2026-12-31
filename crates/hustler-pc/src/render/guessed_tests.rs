//! Combing hair by the look of the picture, on the card and off the game: strands thinned out by dice, whose soft picture is known, in a part of a picture that is marked as hair.
use super::super::super::combed::Combed;
use super::super::super::guessed::Guessed;
use super::passes::whole;
use super::*;

const SIZE: [u32; 2] = [640, 360];
/// The part that is hair: left, top, right, bottom.
const HAIR: [i32; 4] = [120, 60, 520, 300];
const LEAN: f32 = 0.4;

fn half(v: f32) -> u16 {
    if v.abs() <= 6.2e-5 { 0 } else { ((v.to_bits() - 0x3800_0000) >> 13) as u16 }
}

fn dice(n: u32) -> f32 {
    let mut h = n.wrapping_mul(0x9E37_79B1);
    h = (h ^ h >> 15).wrapping_mul(0x85EB_CA77);
    h = (h ^ h >> 13).wrapping_mul(0xC2B2_AE3D);
    (h ^ h >> 16) as f32 / 4_294_967_296.0
}

/// A lock's light at a point, and the picture the engine would draw there in one frame: that, or what is behind it.
fn strand(x: i32, y: i32) -> (f32, f32) {
    let lock = ((x as f32 - LEAN * y as f32 + 1000.0) / 3.0).floor() as u32;
    let (light, share) = (0.2 + 0.8 * dice(lock), 0.3 + 0.5 * dice(lock + 7777));
    let drawn = dice(y as u32 * 4096 + x as u32) < share;
    (light * share + 0.05 * (1.0 - share), if drawn { light } else { 0.05 })
}

fn is_hair(x: i32, y: i32) -> bool {
    x >= HAIR[0] && x < HAIR[2] && y >= HAIR[1] && y < HAIR[3]
}

struct Scene {
    gpu: Gpu,
    textures: [Option<ID3D12Resource>; TEXTURES],
    texels: Vec<u8>,
    guessed: Guessed,
}

fn scene(size: [u32; 2], hair: [i32; 4]) -> Option<Scene> {
    let gpu = Gpu::get()?;
    let target = D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET;
    let colour = texture(&gpu.device, size, DXGI_FORMAT_R16G16B16A16_FLOAT, target);
    let depth = texture(&gpu.device, size, DXGI_FORMAT_R32G8X24_TYPELESS, D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL);
    let motion = texture(&gpu.device, size, DXGI_FORMAT_R16G16_FLOAT, target);
    let texels: Vec<u8> = (0..size[1] as i32)
        .flat_map(|y| (0..size[0] as i32).map(move |x| (x, y)))
        .flat_map(|(x, y)| [half(strand(x, y).1), half(strand(x, y).1 * 0.5), half(0.1), half(0.25)])
        .flat_map(u16::to_le_bytes)
        .collect();
    put(&gpu, &colour, size, DXGI_FORMAT_R16G16B16A16_FLOAT, 8, &texels);
    // SAFETY: plain creations; a list of ours, and a texture that is at home before and after.
    unsafe {
        let heap: ID3D12DescriptorHeap = gpu.device.CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC { Type: D3D12_DESCRIPTOR_HEAP_TYPE_DSV, NumDescriptors: 1, ..Default::default() }).unwrap();
        let view = heap.GetCPUDescriptorHandleForHeapStart();
        let desc = D3D12_DEPTH_STENCIL_VIEW_DESC { Format: DXGI_FORMAT_D32_FLOAT_S8X24_UINT, ViewDimension: D3D12_DSV_DIMENSION_TEXTURE2D, ..Default::default() };
        gpu.device.CreateDepthStencilView(&depth, Some(&desc), view);
        let both = D3D12_CLEAR_FLAG_DEPTH | D3D12_CLEAR_FLAG_STENCIL;
        let rect = windows::Win32::Foundation::RECT { left: hair[0], top: hair[1], right: hair[2], bottom: hair[3] };
        gpu.run(|list| {
            intel_upscaler::turn(list, &[(&depth, D3D12_RESOURCE_STATE_DEPTH_WRITE)], false);
            // (Something else around it, whose lowest bits are not hair's; and more than those bits on the hair.)
            list.ClearDepthStencilView(view, both, 0.1, 0x12, None);
            list.ClearDepthStencilView(view, both, 0.2, 0x85, Some(&[rect]));
            intel_upscaler::turn(list, &[(&depth, D3D12_RESOURCE_STATE_DEPTH_WRITE)], true);
        });
    }
    let mut guessed = Guessed::default();
    guessed.now(&gpu.device, &colour);
    Some(Scene { gpu, textures: [Some(colour), Some(depth), Some(motion), None, None, None, None], texels, guessed })
}

impl Scene {
    fn moves(&self, size: [u32; 2], by: f32) {
        let texel: Vec<u8> = [half(by), 0].into_iter().flat_map(u16::to_le_bytes).collect();
        put(&self.gpu, self.textures[2].as_ref().unwrap(), size, DXGI_FORMAT_R16G16_FLOAT, 4, &texel.repeat((size[0] * size[1]) as usize));
    }

    fn comb(&mut self, size: [u32; 2], times: u32) -> Option<ID3D12Resource> {
        let engines = Dispatch {
            header: Header::of(DISPATCH), list: std::ptr::null_mut(), textures: [Resource::NONE; TEXTURES],
            jitter: [0.0; 2], motion_scale: [2.0, 2.0], render: size, output: size.map(|n| n * 2),
            sharpen: 0, sharpness: 0.0, frame_ms: 33.3, pre_exposure: 1.0, reset: 0, near_far: [10000.0, 0.15], angle: 0.56, metres: 1.0, flags: 0,
        };
        let mut made = None;
        let (device, textures, guessed) = (&self.gpu.device, &self.textures, &mut self.guessed);
        // SAFETY: textures that are there until the list has run.
        self.gpu.run(|list| (0..times).for_each(|_| made = unsafe { guessed.before(device, &engines, list, textures) }));
        made
    }
}

#[test]
fn hair_is_blended_the_way_the_picture_looks_and_nothing_else_is_touched() {
    let Some(mut s) = scene(SIZE, HAIR) else { return };
    let texel = 8usize;
    let row = (SIZE[0] as usize * texel).next_multiple_of(256);
    let was = |s: &Scene, x: i32, y: i32| s.texels[(y as usize * SIZE[0] as usize + x as usize) * texel..][..texel].to_vec();
    let number = |b: &[u8]| {
        let h = u16::from_le_bytes([b[0], b[1]]);
        if h & 0x7FFF == 0 { 0.0 } else { f32::from_bits((u32::from(h & 0x7FFF) << 13) + 0x3800_0000) }
    };
    // Not a number, in the middle of the hair.
    let bad = (300, 180);
    let at = (bad.1 * SIZE[0] as usize + bad.0) * texel;
    s.texels[at..at + 2].copy_from_slice(&0x7E00u16.to_le_bytes());
    let texels = s.texels.clone();
    put(&s.gpu, s.textures[0].as_ref().unwrap(), SIZE, DXGI_FORMAT_R16G16B16A16_FLOAT, texel, &texels);
    s.moves(SIZE, 0.0);

    // (Not for the other ways of combing.)
    for other in [0, 1, 3] {
        let _other = Combed::want(other);
        assert!(s.comb(SIZE, 1).is_none(), "{other} is not this one");
    }
    let _on = Combed::want(4);
    let mut errors = Vec::new();
    for moves in [0.0, 4.0] {
        s.moves(SIZE, moves);
        let made = s.comb(SIZE, 1).expect("a combed picture");
        let is = whole(&s.gpu, &made, SIZE);
        let (mut before, mut after, mut many, mut other) = (0.0f64, 0.0f64, 0u32, 0u32);
        for y in 0..SIZE[1] as i32 {
            for x in 0..SIZE[0] as i32 {
                let now = &is[y as usize * row + x as usize * texel..][..texel];
                let own = was(&s, x, y);
                assert_eq!(now[6..8], own[6..8], "the fourth value at {x}, {y}");
                if !is_hair(x, y) || (x as usize, y as usize) == bad {
                    other += u32::from(now[..] != own[..]);
                    continue;
                }
                assert!(number(now).is_finite() && number(now) < 1.1, "{} at {x}, {y}", number(now));
                if x > HAIR[0] + 16 && x < HAIR[2] - 16 && y > HAIR[1] + 16 && y < HAIR[3] - 16 {
                    let soft = f64::from(strand(x, y).0);
                    before += (f64::from(number(&own)) - soft).powi(2);
                    after += (f64::from(number(now)) - soft).powi(2);
                    many += 1;
                }
            }
        }
        assert_eq!(other, 0, "pixels that are no hair and changed (moving {moves})");
        let [before, after] = [before, after].map(|e| (e / f64::from(many)).sqrt());
        println!("moving by {}: error against soft hair {before:.3} -> {after:.3}", moves * 2.0);
        errors.push((before, after));
    }
    assert!(errors[0].1 < 0.6 * errors[0].0, "{errors:?}");
    assert!((errors[1].1 - errors[0].1).abs() < 1e-9, "moving or not is the same: {errors:?}");
}

/// What it costs (a measurement).
#[test]
#[ignore = "prints times"]
fn what_guessing_takes() {
    const DRAWN: [u32; 2] = [1920, 1080];
    for (name, hair) in [("no hair", [0, 0, 8, 8]), ("a head as close as can be", [700, 200, 1140, 800]), ("hair everywhere", [0, 0, 1920, 1080])] {
        let Some(mut s) = scene(DRAWN, hair) else { return };
        let _on = Combed::want(4);
        let mut took = [f64::MAX; 2];
        for _ in 0..5 {
            for (n, took) in [100u32, 300].into_iter().zip(&mut took) {
                let begun = std::time::Instant::now();
                s.comb(DRAWN, n);
                *took = took.min(begun.elapsed().as_secs_f64() * 1000.0);
            }
        }
        println!("{name}: {:.3} ms a frame", (took[1] - took[0]) / 200.0);
    }
}
