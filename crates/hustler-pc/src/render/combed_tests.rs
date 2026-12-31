//! Combing hair, on the card and off the game: strands thinned out by dice, whose soft picture and direction are known, packed as the engine packs them.
use super::super::super::combed::{Combed, Sight};
use super::passes::whole;
use super::*;

const SIZE: [u32; 2] = [640, 360];
/// The part that is hair: left, top, right, bottom.
const HAIR: [i32; 4] = [120, 60, 520, 300];
const LEAN: f32 = 0.4;
const BEHIND: f32 = 0.05;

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
    (light * share + BEHIND * (1.0 - share), if drawn { light } else { BEHIND })
}

type V = [f32; 3];
const EYE: Eye = Eye { at: [0.0; 3], up: [0.047_968_47, -0.116_254_2, 0.992_060_4], right: [-0.924_400_3, -0.381_423_5, 0.0], forward: [0.378_395_2, -0.917_061, -0.125_761_7] };
const SIGHT: Sight = Sight { eye: EYE, angle: 0.865, aspect: 16.0 / 9.0 };

fn dot(a: V, b: V) -> f32 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}

fn long(a: V) -> V {
    let l = dot(a, a).sqrt();
    a.map(|v| v / l)
}

/// A strand in the world that runs along (`LEAN`, 1) in the picture, and leans to or away from the eye by dice.
fn strand_at(x: i32, y: i32, size: [u32; 2]) -> V {
    let (up, across) = (1.0 / (SIGHT.angle / 2.0).tan(), 1.0 / (SIGHT.angle / 2.0).tan() / SIGHT.aspect);
    let [w, h] = size.map(|n| n as f32);
    let (u, v) = ((x as f32 + 0.5) / w * 2.0 - 1.0, 1.0 - (y as f32 + 0.5) / h * 2.0);
    let tz = (dice((y * 7919 + x) as u32) - 0.5) * 2.0 / h;
    let (tx, ty) = ((LEAN / w - u * tz) / across, (-1.0 / h - v * tz) / up);
    long(std::array::from_fn(|i| tx * EYE.right[i] + ty * EYE.up[i] - tz * EYE.forward[i]))
}

/// The two textures' texels of a strand and a normal across it.
fn packed(t: V, n: V) -> [[u8; 4]; 2] {
    let [x, y, z] = n;
    let sum = x.abs() + y.abs() + z.abs();
    let fold = (-z / sum).max(0.0);
    let [a, b] = [x, y].map(|v| v / sum + if v >= 0.0 { fold } else { -fold });
    let bits = (2047.5 * b + 2047.5) as u32 | ((2047.5 * a + 2047.5) as u32) << 12;
    let s = if z >= 0.0 { 1.0 } else { -1.0 };
    let k = 1.0 / (s + z);
    let (p, q) = (dot(t, [x * x * k - s, x * y * k, x]), dot(t, [s * x * y * k, s * y * y * k - 1.0, s * y]));
    let says = u8::from(p.abs() < q.abs()) | u8::from(q < 0.0) << 1 | u8::from(p < 0.0) << 2;
    let [low, middle, high, _] = bits.to_le_bytes();
    // (The numbers beside them are others' business.)
    [[77, low, middle, high], [(p.abs().min(q.abs()) * std::f32::consts::SQRT_2 * 255.0 + 0.5) as u8, says << 4 | 9, 12, 240]]
}

struct Scene {
    gpu: Gpu,
    colour: ID3D12Resource,
    hair: [ID3D12Resource; 3],
    texels: Vec<u8>,
    drawn: Vec<bool>,
    combed: Combed,
}

fn scene(size: [u32; 2], hair: [i32; 4], bad: Option<usize>) -> Option<Scene> {
    let gpu = Gpu::get()?;
    let formats = [DXGI_FORMAT_R16G16B16A16_FLOAT, DXGI_FORMAT_R32G32_UINT, DXGI_FORMAT_R8G8B8A8_UNORM, DXGI_FORMAT_R8G8B8A8_UNORM];
    let [colour, strands, normals, directions] = formats.map(|f| texture(&gpu.device, size, f, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS));
    let inside = |x: i32, y: i32| x >= hair[0] && x < hair[2] && y >= hair[1] && y < hair[3];
    let (mut texels, mut numbers, mut across, mut along, mut drawn) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for (y, x) in (0..size[1] as i32).flat_map(|y| (0..size[0] as i32).map(move |x| (y, x))) {
        let (_, light) = strand(x, y);
        let is = inside(x, y) && light != BEHIND;
        let colour = [half(if inside(x, y) { light } else { dice((x + y * 5000) as u32) }), half(light * 0.5), half(0.1), half(0.25)];
        texels.extend(colour.into_iter().flat_map(u16::to_le_bytes));
        numbers.extend(if is { [0x8005_6660u32, 77] } else { [0; 2] }.into_iter().flat_map(u32::to_le_bytes));
        let t = strand_at(x, y, size);
        let any: V = std::array::from_fn(|i| dice((x * 31 + y * 1777) as u32 + i as u32 * 999) - 0.5);
        let [n, d] = packed(t, long(std::array::from_fn(|i| any[i] - dot(any, t) * t[i])));
        across.extend(n);
        along.extend(if is { d } else { [0; 4] });
        drawn.push(is);
    }
    if let Some(at) = bad {
        texels[at * 8..at * 8 + 2].copy_from_slice(&0x7E00u16.to_le_bytes());
    }
    for (texture, format, texel, bytes) in [(&colour, formats[0], 8, &texels), (&strands, formats[1], 8, &numbers), (&normals, formats[2], 4, &across), (&directions, formats[3], 4, &along)] {
        put(&gpu, texture, size, format, texel, bytes);
    }
    let mut combed = Combed::default();
    combed.now(&gpu.device, &colour);
    Some(Scene { gpu, colour, hair: [strands, normals, directions], texels, drawn, combed })
}

impl Scene {
    fn comb(&mut self, size: [u32; 2], times: u32) -> Option<ID3D12Resource> {
        let mut made = None;
        let (device, colour, hair, combed) = (&self.gpu.device, &self.colour, &self.hair, &mut self.combed);
        // SAFETY: textures that are there until the list has run.
        self.gpu.run(|list| (0..times).for_each(|_| made = unsafe { combed.before(device, list, colour, hair.each_ref(), size, SIGHT) }));
        made
    }
}

#[test]
fn hair_is_blended_along_its_strands_and_nothing_else_is_touched() {
    let bad = (180 * SIZE[0] + 300) as usize;
    let Some(mut s) = scene(SIZE, HAIR, Some(bad)) else { return };
    let off = Combed::want(0);
    assert!(s.comb(SIZE, 1).is_none(), "it is not wanted");
    drop(off);
    let mut errors = Vec::new();
    for how in 1..=3 {
        let _on = Combed::want(how);
        let made = s.comb(SIZE, 1).expect("a combed picture");
        let is = whole(&s.gpu, &made, SIZE);
        let texel = 8usize;
        let row = (SIZE[0] as usize * texel).next_multiple_of(256);
        let number = |b: &[u8]| {
            let h = u16::from_le_bytes([b[0], b[1]]);
            if h & 0x7FFF == 0 { 0.0 } else { f32::from_bits((u32::from(h & 0x7FFF) << 13) + 0x3800_0000) }
        };
        let (mut before, mut after, mut many) = (0.0f64, 0.0f64, 0u32);
        for (y, x) in (0..SIZE[1] as i32).flat_map(|y| (0..SIZE[0] as i32).map(move |x| (y, x))) {
            let n = (y as u32 * SIZE[0] + x as u32) as usize;
            let (now, was) = (&is[y as usize * row + x as usize * texel..][..texel], &s.texels[n * texel..][..texel]);
            assert_eq!(now[6..8], was[6..8], "the fourth value at {x}, {y}");
            let beside = (-1..=1).flat_map(|b| (-1..=1).map(move |a| (x + a, y + b))).any(|(x, y)| {
                x >= 0 && y >= 0 && x < SIZE[0] as i32 && y < SIZE[1] as i32 && s.drawn[(y as u32 * SIZE[0] + x as u32) as usize]
            });
            if !beside {
                assert_eq!(now, was, "at {x}, {y} there is no hair");
                continue;
            }
            assert!(number(now).is_finite() && number(now) < 1.1, "{} at {x}, {y}", number(now));
            if n != bad && x > HAIR[0] + 16 && x < HAIR[2] - 16 && y > HAIR[1] + 16 && y < HAIR[3] - 16 {
                let soft = f64::from(strand(x, y).0);
                before += (f64::from(number(was)) - soft).powi(2);
                after += (f64::from(number(now)) - soft).powi(2);
                many += 1;
            }
        }
        let [before, after] = [before, after].map(|e| (e / f64::from(many)).sqrt());
        println!("{how}: error against soft hair {before:.3} -> {after:.3}");
        errors.push(after / before);
    }
    // (Strands as straight as these are the better for more of it.)
    assert!(errors[0] < 0.55 && errors[1] < errors[0] && errors[2] < errors[1], "{errors:?}");
}

/// What it costs (a measurement).
#[test]
#[ignore = "prints times"]
fn what_combing_takes() {
    const DRAWN: [u32; 2] = [1920, 1080];
    for (name, hair) in [("no hair", [0, 0, 8, 8]), ("a head as close as can be", [700, 200, 1140, 800]), ("hair everywhere", [0, 0, 1920, 1080])] {
        let Some(mut s) = scene(DRAWN, hair, None) else { return };
        for how in 1..=3 {
            let _on = Combed::want(how);
            let mut took = [f64::MAX; 2];
            for _ in 0..5 {
                for (n, took) in [100u32, 300].into_iter().zip(&mut took) {
                    let begun = std::time::Instant::now();
                    s.comb(DRAWN, n);
                    *took = took.min(begun.elapsed().as_secs_f64() * 1000.0);
                }
            }
            println!("{name}, {how}: {:.3} ms a frame", (took[1] - took[0]) / 200.0);
        }
    }
}
