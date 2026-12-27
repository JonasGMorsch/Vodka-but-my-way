//! `4dccdd0` and `4dcd7d0`: the sound engine's second-order filters over 256
//! samples in place, one after the other two times and once.
//!
//! Each sample needs the two before it, so the title's first waits ten cycles
//! for every sample; its second takes four at a time, but asks a function 32
//! times for the numbers it does that with. Here eight are taken at a time:
//! what each gets from the eight that go in, and from the two numbers the
//! filter keeps, is one sum of products. As the title's own two ways these
//! differ in how they round; the tests hold ours to the title's distance from
//! the exact answer. (Sums of the samples in and out themselves are further
//! off: what a filter keeps is small where it hardly changes the sound.)

use std::arch::x86_64::*;

const SAMPLES: usize = 256;

/// What eight samples out get from what goes in and from what is kept.
#[repr(C, align(32))]
struct Eight {
    /// `[i][n]`: sample n from the i-th in.
    own: [[f32; 8]; 8],
    /// From the first and the second number kept, taken together (their sum
    /// where the filter's poles are low, their difference where they are
    /// high: eight times one less seven times the other would lose bits).
    both: [f32; 8],
    second: [f32; 8],
}

#[inline(always)]
fn eight(b0: f32, b1: f32, b2: f32, a1: f32, a2: f32, side: f64) -> Eight {
    let (b0, b1, b2, a1, a2) = (f64::from(b0), f64::from(b1), f64::from(b2), f64::from(a1), f64::from(a2));
    // One sample in, seven of silence: what comes out.
    let mut padded = [0.0f32; 16];
    padded[8] = b0 as f32;
    let (mut s1, mut s2) = (b1 - a1 * b0, b2 - a2 * b0);
    // The same with only the first number kept: 1, -a1, ...
    let (mut g, mut before) = (1.0f64, 0.0f64);
    let mut e = Eight { own: [[0.0; 8]; 8], both: [0.0; 8], second: [0.0; 8] };
    for n in 0..8 {
        e.both[n] = g as f32;
        e.second[n] = (before - side * g) as f32;
        (g, before) = (-a1 * g - a2 * before, g);
        if n < 7 {
            padded[9 + n] = s1 as f32;
            (s1, s2) = (s2 - a1 * s1, -a2 * s1);
        }
    }
    for i in 0..8 {
        e.own[i].copy_from_slice(&padded[8 - i..16 - i]);
    }
    e
}

/// The filter's numbers in every place.
#[derive(Clone, Copy)]
struct Wide {
    b1: __m256,
    b2: __m256,
    a1: __m256,
    a2: __m256,
    side: __m256,
}

/// Eight samples from `$from`, out to `$y`; the kept `$s1`, `$s2`.
macro_rules! step {
    ($e:ident, $w:ident, $from:expr, $y:ident, $s1:ident, $s2:ident) => {{
        let from: *const f32 = $from;
        macro_rules! own {
            ($i:literal) => {
                (_mm256_load_ps($e.own[$i].as_ptr()), _mm256_broadcast_ss(&*from.add($i)))
            };
        }
        let (c0, i0) = own!(0);
        let (c1, i1) = own!(1);
        let (c2, i2) = own!(2);
        let (c3, i3) = own!(3);
        let (c4, i4) = own!(4);
        let (c5, i5) = own!(5);
        let (c6, i6) = own!(6);
        let (c7, i7) = own!(7);
        let p = _mm256_fmadd_ps(c0, i0, _mm256_mul_ps(c1, i1));
        let q = _mm256_fmadd_ps(c2, i2, _mm256_mul_ps(c3, i3));
        let r = _mm256_fmadd_ps(c4, i4, _mm256_mul_ps(c5, i5));
        let s = _mm256_fmadd_ps(c6, i6, _mm256_mul_ps(c7, i7));
        let sum = _mm256_add_ps(_mm256_add_ps(p, q), _mm256_add_ps(r, s));
        let both = _mm256_fmadd_ps($s2, $w.side, $s1);
        let sum = _mm256_fmadd_ps($s2, _mm256_load_ps($e.second.as_ptr()), sum);
        $y = _mm256_fmadd_ps(both, _mm256_load_ps($e.both.as_ptr()), sum);
        // What the last two leave behind.
        let top = _mm256_permute2f128_ps::<0x11>($y, $y);
        let (y7, y6) = (_mm256_permute_ps::<0xff>(top), _mm256_permute_ps::<0xaa>(top));
        let rest = _mm256_fnmadd_ps(y6, $w.a2, _mm256_mul_ps(i6, $w.b2));
        $s2 = _mm256_fnmadd_ps(y7, $w.a2, _mm256_mul_ps(i7, $w.b2));
        $s1 = _mm256_add_ps(_mm256_fnmadd_ps(y7, $w.a1, _mm256_mul_ps(i7, $w.b1)), rest);
    }};
}

#[repr(C, align(32))]
struct Space([f32; 8]);

macro_rules! start {
    ($b0:ident, $b1:ident, $b2:ident, $a1:ident, $a2:ident) => {{
        let side = if $a1 < 0.0 { 1.0 } else { -1.0 };
        let wide = Wide {
            b1: _mm256_set1_ps($b1),
            b2: _mm256_set1_ps($b2),
            a1: _mm256_set1_ps($a1),
            a2: _mm256_set1_ps($a2),
            side: _mm256_set1_ps(side),
        };
        (eight($b0, $b1, $b2, $a1, $a2, f64::from(side)), wide)
    }};
}

/// `4dccdd0`: the filter two times. `state`: the two numbers each keeps, which
/// are what the next sample out and the one after it get from those so far.
pub(super) unsafe extern "win64" fn twice(
    samples: *mut f32,
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    state: *mut [f32; 4],
) {
    // SAFETY: the title's arguments (AVX2 and FMA are there: `install`).
    unsafe { twice_by_eight(samples, b0, b1, b2, a1, a2, state) }
}

#[target_feature(enable = "avx2,fma")]
unsafe fn twice_by_eight(samples: *mut f32, b0: f32, b1: f32, b2: f32, a1: f32, a2: f32, state: *mut [f32; 4]) {
    // SAFETY: 256 samples and the state, as the title reads and writes them.
    unsafe {
        let (e, w) = start!(b0, b1, b2, a1, a2);
        let had = *state;
        let (mut s1, mut s2) = (_mm256_set1_ps(had[0]), _mm256_set1_ps(had[1]));
        let (mut t1, mut t2) = (_mm256_set1_ps(had[2]), _mm256_set1_ps(had[3]));
        let mut space = Space([0.0; 8]);
        // (Unknown to the compiler, which would shuffle the eight out of a register instead.)
        let again = std::hint::black_box(space.0.as_mut_ptr());
        // The second time is always eight behind the first, so neither waits for the other.
        let mut m;
        step!(e, w, samples, m, s1, s2);
        _mm256_store_ps(again, m);
        let mut at = 8;
        while at < SAMPLES {
            let y;
            step!(e, w, again, y, t1, t2);
            step!(e, w, samples.add(at), m, s1, s2);
            _mm256_store_ps(again, m);
            _mm256_storeu_ps(samples.add(at - 8), y);
            at += 8;
        }
        let y;
        step!(e, w, again, y, t1, t2);
        _mm256_storeu_ps(samples.add(SAMPLES - 8), y);
        *state = [_mm256_cvtss_f32(s1), _mm256_cvtss_f32(s2), _mm256_cvtss_f32(t1), _mm256_cvtss_f32(t2)];
    }
}

/// `4dcd7d0`: the filter once. `state`: the last sample out, the one before
/// it, and the same two of those in.
pub(super) unsafe extern "win64" fn once(
    samples: *mut f32,
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    state: *mut [f32; 4],
) {
    // SAFETY: the title's arguments (AVX2 and FMA are there: `install`).
    unsafe { once_by_eight(samples, b0, b1, b2, a1, a2, state) }
}

#[target_feature(enable = "avx2,fma")]
unsafe fn once_by_eight(samples: *mut f32, b0: f32, b1: f32, b2: f32, a1: f32, a2: f32, state: *mut [f32; 4]) {
    // SAFETY: as `twice_by_eight`.
    unsafe {
        let (e, w) = start!(b0, b1, b2, a1, a2);
        let [y7, y6, x7, x6] = *state;
        let mut s1 = _mm256_set1_ps((b1 * x7 - a1 * y7) + (b2 * x6 - a2 * y6));
        let mut s2 = _mm256_set1_ps(b2 * x7 - a2 * y7);
        let last_in = *samples.add(SAMPLES - 2).cast::<[f32; 2]>();
        let mut at = 0;
        while at < SAMPLES {
            let y;
            step!(e, w, samples.add(at), y, s1, s2);
            _mm256_storeu_ps(samples.add(at), y);
            at += 8;
        }
        let last_out = *samples.add(SAMPLES - 2).cast::<[f32; 2]>();
        *state = [last_out[1], last_out[0], last_in[1], last_in[0]];
    }
}

/// One of the two functions.
#[cfg(test)]
pub(super) type Filter = unsafe extern "win64" fn(*mut f32, f32, f32, f32, f32, f32, *mut [f32; 4]);
