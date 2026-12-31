//! Calming the movement of hair, on the card and off the game: strands that swing around a known mean, and all else to be left as it is.
use super::super::super::calmed::Calmed;
use super::passes::whole;
use super::*;

const SIZE: [u32; 2] = [320, 180];
/// The part that is hair: left, top, right, bottom.
const HAIR: [i32; 4] = [60, 30, 260, 150];
const MEAN: [f32; 2] = [6.0, -3.0];

fn half(v: f32) -> u16 {
    let sign = if v < 0.0 { 0x8000 } else { 0 };
    if v.abs() <= 6.2e-5 { sign } else { sign | ((v.abs().to_bits() - 0x3800_0000) >> 13) as u16 }
}

fn number(b: &[u8]) -> f32 {
    of_half(u16::from_le_bytes([b[0], b[1]]))
}

fn dice(n: u32) -> f32 {
    let mut h = n.wrapping_mul(0x9E37_79B1);
    h = (h ^ h >> 15).wrapping_mul(0x85EB_CA77);
    h = (h ^ h >> 13).wrapping_mul(0xC2B2_AE3D);
    (h ^ h >> 16) as f32 / 4_294_967_296.0
}

#[test]
fn a_lock_moves_as_one_and_nothing_else_is_touched() {
    let Some(gpu) = Gpu::get() else { return };
    let inside = |x: i32, y: i32| x >= HAIR[0] && x < HAIR[2] && y >= HAIR[1] && y < HAIR[3];
    // A gap in it, and a strand that is alone.
    let is = |x: i32, y: i32| (inside(x, y) && (x, y) != (100, 100)) || (x, y) == (20, 20);
    let bad = (150, 90);
    let (mut texels, mut numbers) = (Vec::new(), Vec::new());
    for (y, x) in (0..SIZE[1] as i32).flat_map(|y| (0..SIZE[0] as i32).map(move |x| (y, x))) {
        let n = (y * 1000 + x) as u32;
        let v = if (x, y) == bad { [f32::INFINITY; 2] } else if is(x, y) { [MEAN[0] + 8.0 * (dice(n) - 0.5), MEAN[1] + 8.0 * (dice(n + 777_777) - 0.5)] } else { [dice(n) - 0.5, dice(n + 9) * 40.0] };
        texels.extend(v.map(|v| if v.is_infinite() { 0x7C00 } else { half(v) }).into_iter().flat_map(u16::to_le_bytes));
        numbers.extend(if is(x, y) { [0x8005_6660u32, 77] } else { [0; 2] }.into_iter().flat_map(u32::to_le_bytes));
    }
    let [movement, strands] = [DXGI_FORMAT_R16G16_FLOAT, DXGI_FORMAT_R32G32_UINT].map(|f| texture(&gpu.device, SIZE, f, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS));
    put(&gpu, &movement, SIZE, DXGI_FORMAT_R16G16_FLOAT, 4, &texels);
    put(&gpu, &strands, SIZE, DXGI_FORMAT_R32G32_UINT, 8, &numbers);
    let mut calmed = Calmed::default();
    calmed.now(&gpu.device, &movement);
    let mut run = || {
        let mut made = None;
        // SAFETY: textures that are there until the list has run.
        gpu.run(|list| made = unsafe { calmed.before(&gpu.device, list, &movement, &strands) });
        made
    };
    let off = Calmed::want(0);
    assert!(run().is_none(), "it is not wanted");
    drop(off);
    let mut spreads = Vec::new();
    for how in 1..=3 {
        let _on = Calmed::want(how);
        let made = run().expect("a calmed movement");
        let now = whole(&gpu, &made, SIZE);
        let row = (SIZE[0] as usize * 4).next_multiple_of(256);
        let (mut before, mut after, mut many, mut worst) = (0.0f64, 0.0f64, 0u32, 0.0f64);
        for (y, x) in (0..SIZE[1] as i32).flat_map(|y| (0..SIZE[0] as i32).map(move |x| (y, x))) {
            let (now, was) = (&now[y as usize * row + x as usize * 4..][..4], &texels[(y as usize * SIZE[0] as usize + x as usize) * 4..][..4]);
            if !inside(x, y) {
                assert_eq!(now, was, "at {x}, {y} there is no other hair");
                continue;
            }
            let v = [number(now), number(&now[2..])];
            assert!(v.into_iter().all(f32::is_finite), "{v:?} at {x}, {y}");
            let off = |v: [f32; 2]| v.into_iter().zip(MEAN).map(|(v, m)| f64::from(v - m).powi(2)).sum::<f64>();
            assert!(off(v) < 4.0 * 4.0 * 2.0, "{v:?} at {x}, {y}");
            // The Gauss of all hair around it, as it is written down.
            let reach = [2, 4, 6][how as usize - 1];
            let mut sum = [0.0f64; 3];
            for (b, a) in (-reach..=reach).flat_map(|b| (-reach..=reach).map(move |a| (b, a))) {
                let (i, j) = (x + a, y + b);
                if is(i, j) && (i, j) != bad {
                    let texel = &texels[(j as usize * SIZE[0] as usize + i as usize) * 4..][..4];
                    let w = (-2.0 / f64::from(reach * reach) * f64::from(a * a + b * b)).exp();
                    for (sum, v) in sum.iter_mut().zip([number(texel), number(&texel[2..]), 1.0]) {
                        *sum += w * f64::from(v);
                    }
                }
            }
            for (v, sum_of) in v.into_iter().zip(sum) {
                worst = worst.max((f64::from(v) - sum_of / sum[2]).abs());
            }
            if (x, y) != bad && (x, y) != (100, 100) {
                before += off([number(was), number(&was[2..])]);
                after += off(v);
                many += 1;
            }
        }
        let [before, after] = [before, after].map(|e| (e / f64::from(many)).sqrt());
        println!("{how}: off the mean by {before:.2} -> {after:.2} pixels; at most {worst:.4} off what is meant");
        assert!(worst < 0.01, "{how}: {worst} pixels off the mean that is meant");
        spreads.push(after / before);
    }
    assert!(spreads[0] < 0.45 && spreads[1] < spreads[0] && spreads[2] < spreads[1] && spreads[2] < 0.15, "{spreads:?}");
}

/// What it costs (a measurement).
#[test]
#[ignore = "prints times"]
fn what_calming_takes() {
    const DRAWN: [u32; 2] = [1920, 1080];
    let Some(gpu) = Gpu::get() else { return };
    for (name, hair) in [("no hair", [0, 0, 0, 0]), ("a head as close as can be", [700, 200, 1140, 800]), ("hair everywhere", [0, 0, 1920, 1080])] {
        let [movement, strands] = [DXGI_FORMAT_R16G16_FLOAT, DXGI_FORMAT_R32G32_UINT].map(|f| texture(&gpu.device, DRAWN, f, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS));
        let all = (0..DRAWN[1]).flat_map(|y| (0..DRAWN[0]).map(move |x| (x, y)));
        let numbers: Vec<u8> = all.flat_map(|(x, y)| [u32::from(x >= hair[0] && x < hair[2] && y >= hair[1] && y < hair[3]), 0]).flat_map(u32::to_le_bytes).collect();
        put(&gpu, &movement, DRAWN, DXGI_FORMAT_R16G16_FLOAT, 4, &vec![0; (DRAWN[0] * DRAWN[1] * 4) as usize]);
        put(&gpu, &strands, DRAWN, DXGI_FORMAT_R32G32_UINT, 8, &numbers);
        let mut calmed = Calmed::default();
        calmed.now(&gpu.device, &movement);
        for how in 1..=3 {
            let _on = Calmed::want(how);
            let mut took = [f64::MAX; 2];
            for _ in 0..5 {
                for (n, took) in [100u32, 300].into_iter().zip(&mut took) {
                    let begun = std::time::Instant::now();
                    // SAFETY: textures that are there until the list has run.
                    gpu.run(|list| (0..n).for_each(|_| drop(unsafe { calmed.before(&gpu.device, list, &movement, &strands) })));
                    *took = took.min(begun.elapsed().as_secs_f64() * 1000.0);
                }
            }
            println!("{name}, {how}: {:.3} ms a frame", (took[1] - took[0]) / 200.0);
        }
    }
}
