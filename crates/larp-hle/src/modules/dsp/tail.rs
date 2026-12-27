//! The late part of a long reverb response, in pieces eight times as long.
//!
//! The title's responses are 65 to 103 partitions of 1024 samples, and each
//! block of input was multiplied with every one of them: megabytes read per
//! block and channel. A partition only has to be short where its sound comes
//! right after the input. From [`FIRST`] blocks on, the same response is
//! convolved in partitions of [`LONG`] samples, once every eight blocks:
//! the same sound for about a fifth of the multiplications.
//!
//! The title's partition `p` is the spectrum (without its last bin, 24 kHz)
//! of response samples `(p - 1) * 1024 ..  (p + 1) * 1024`, halved; its
//! neighbours share half their samples, so the response can be read back.

use std::arch::x86_64::*;
use std::sync::OnceLock;

use super::conv::BLOCK;

/// The lags the short partitions still do, in blocks.
pub(super) const FIRST: usize = LONG / BLOCK;
const LONG: usize = 8 * BLOCK;

/// Real transforms of `2 * m` samples to bins `0..m` and back, through a
/// complex one of `m`.
pub(super) struct RealFft {
    m: usize,
    rev: Vec<u16>,
    /// `e^(-i pi k / half)` for each half = 1, 2, 4.. m / 2, one after the other.
    turn: [Vec<f32>; 2],
    /// `e^(-i pi k / m)`.
    split: [Vec<f32>; 2],
}

fn turns(half: usize) -> impl Iterator<Item = (f32, f32)> {
    (0..half).map(move |k| {
        let (s, c) = (std::f64::consts::PI * k as f64 / half as f64).sin_cos();
        (c as f32, -s as f32)
    })
}

impl RealFft {
    fn new(m: usize) -> Self {
        let bits = m.trailing_zeros();
        let (c, s) = (0..bits).flat_map(|b| turns(1 << b)).unzip();
        let (sc, ss) = turns(m).unzip();
        Self { m, rev: (0..m).map(|i| (i as u16).reverse_bits() >> (16 - bits)).collect(), turn: [c, s], split: [sc, ss] }
    }

    /// The two sizes in use: a title's partition, and a long one.
    pub(super) fn short() -> &'static Self {
        static PLAN: OnceLock<RealFft> = OnceLock::new();
        PLAN.get_or_init(|| Self::new(BLOCK))
    }
    fn long() -> &'static Self {
        static PLAN: OnceLock<RealFft> = OnceLock::new();
        PLAN.get_or_init(|| Self::new(LONG))
    }

    /// Complex, forward. (Backward is forward with real and imaginary parts
    /// changed over, before and after.)
    #[target_feature(enable = "avx2,fma")]
    fn complex(&self, x: &[[f32; 2]], re: &mut [f32], im: &mut [f32]) {
        let m = self.m;
        assert!(m >= 16 && [x.len(), re.len(), im.len()] == [m; 3]);
        for (i, (re, im)) in re.as_chunks_mut::<4>().0.iter_mut().zip(im.as_chunks_mut::<4>().0).enumerate() {
            let a = self.rev[4 * i] as usize;
            let (b, c, d) = (a + m / 2, a + m / 4, a + m / 2 + m / 4);
            let ([ar, ai], [br, bi], [cr, ci], [dr, di]) = (x[a], x[b], x[c], x[d]);
            let (r0, r1, i0, i1) = (ar + br, ar - br, ai + bi, ai - bi);
            let (r2, r3, i2, i3) = (cr + dr, cr - dr, ci + di, ci - di);
            *re = [r0 + r2, r1 + i3, r0 - r2, r1 - i3];
            *im = [i0 + i2, i1 - r3, i0 - i2, i1 + r3];
        }
        for (r, i) in re.as_chunks_mut::<8>().0.iter_mut().zip(im.as_chunks_mut::<8>().0) {
            for k in 0..4 {
                let (c, s) = (self.turn[0][3 + k], self.turn[1][3 + k]);
                let (tr, ti) = (r[4 + k] * c - i[4 + k] * s, r[4 + k] * s + i[4 + k] * c);
                (r[4 + k], i[4 + k]) = (r[k] - tr, i[k] - ti);
                (r[k], i[k]) = (r[k] + tr, i[k] + ti);
            }
        }
        // Small pieces to the end before the next, so that they stay in the
        // first cache; then the last stages over everything.
        let piece = m.min(2048);
        for at in (0..m).step_by(piece) {
            self.stages(&mut re[at..at + piece], &mut im[at..at + piece], 8);
        }
        self.stages(re, im, piece);
    }

    /// The stages from blocks of `half` up to the whole of `re` and `im`.
    #[target_feature(enable = "avx2,fma")]
    fn stages(&self, re: &mut [f32], im: &mut [f32], mut half: usize) {
        while half < re.len() {
            let c = &self.turn[0][half - 1..2 * half - 1];
            let s = &self.turn[1][half - 1..2 * half - 1];
            for (re, im) in re.chunks_exact_mut(2 * half).zip(im.chunks_exact_mut(2 * half)) {
                let ((ar, br), (ai, bi)) = (re.split_at_mut(half), im.split_at_mut(half));
                for k in (0..half).step_by(8) {
                    // SAFETY: all six slices hold `half` floats, a multiple of 8.
                    unsafe {
                        let (cr, ci) = (_mm256_loadu_ps(c.as_ptr().add(k)), _mm256_loadu_ps(s.as_ptr().add(k)));
                        let (xr, xi) = (_mm256_loadu_ps(ar.as_ptr().add(k)), _mm256_loadu_ps(ai.as_ptr().add(k)));
                        let (yr, yi) = (_mm256_loadu_ps(br.as_ptr().add(k)), _mm256_loadu_ps(bi.as_ptr().add(k)));
                        let tr = _mm256_fmsub_ps(yr, cr, _mm256_mul_ps(yi, ci));
                        let ti = _mm256_fmadd_ps(yr, ci, _mm256_mul_ps(yi, cr));
                        _mm256_storeu_ps(ar.as_mut_ptr().add(k), _mm256_add_ps(xr, tr));
                        _mm256_storeu_ps(ai.as_mut_ptr().add(k), _mm256_add_ps(xi, ti));
                        _mm256_storeu_ps(br.as_mut_ptr().add(k), _mm256_sub_ps(xr, tr));
                        _mm256_storeu_ps(bi.as_mut_ptr().add(k), _mm256_sub_ps(xi, ti));
                    }
                }
            }
            half *= 2;
        }
    }

    /// `2 * m` samples to bins `0..m` (the bin at half the rate is dropped,
    /// as in the title's responses).
    #[target_feature(enable = "avx2,fma")]
    pub(super) fn forward(&self, x: &[f32], re: &mut [f32], im: &mut [f32]) {
        let m = self.m;
        self.complex(x.as_chunks::<2>().0, re, im);
        re[0] += im[0];
        im[0] = 0.0;
        let (sc, ss) = (&self.split[0][..m], &self.split[1][..m]);
        let mut first = 1;
        while first + 8 <= m / 2 {
            let (k, j) = (first, m - first - 7);
            // SAFETY: k + 8 <= m / 2 < j and j + 8 <= m; all four hold m floats.
            unsafe {
                let half = _mm256_set1_ps(0.5);
                let (zr, zi) = (_mm256_loadu_ps(re.as_ptr().add(k)), _mm256_loadu_ps(im.as_ptr().add(k)));
                let (yr, yi) = (turned(re.as_ptr().add(j)), turned(im.as_ptr().add(j)));
                let er = _mm256_mul_ps(half, _mm256_add_ps(zr, yr));
                let ei = _mm256_mul_ps(half, _mm256_sub_ps(zi, yi));
                let or = _mm256_mul_ps(half, _mm256_add_ps(zi, yi));
                let oi = _mm256_mul_ps(half, _mm256_sub_ps(yr, zr));
                let (c, s) = (_mm256_loadu_ps(sc.as_ptr().add(k)), _mm256_loadu_ps(ss.as_ptr().add(k)));
                let tr = _mm256_fmsub_ps(or, c, _mm256_mul_ps(oi, s));
                let ti = _mm256_fmadd_ps(or, s, _mm256_mul_ps(oi, c));
                _mm256_storeu_ps(re.as_mut_ptr().add(k), _mm256_add_ps(er, tr));
                _mm256_storeu_ps(im.as_mut_ptr().add(k), _mm256_add_ps(ei, ti));
                put_turned(re.as_mut_ptr().add(j), _mm256_sub_ps(er, tr));
                put_turned(im.as_mut_ptr().add(j), _mm256_sub_ps(ti, ei));
            }
            first += 8;
        }
        for k in first..=m / 2 {
            let j = m - k;
            let (zr, zi, yr, yi) = (re[k], im[k], re[j], im[j]);
            // Even samples' bin E = (Z + Y*) / 2 and odd ones' O = (Z - Y*) / 2i.
            let (er, ei) = (0.5 * (zr + yr), 0.5 * (zi - yi));
            let (or, oi) = (0.5 * (zi + yi), 0.5 * (yr - zr));
            let (c, s) = (self.split[0][k], self.split[1][k]);
            let (tr, ti) = (or * c - oi * s, or * s + oi * c);
            (re[k], im[k]) = (er + tr, ei + ti);
            (re[j], im[j]) = (er - tr, ti - ei);
        }
    }

    /// Bins `0..m` to samples, not scaled (`2 * m` times too large). Uses up
    /// `re` and `im`.
    #[target_feature(enable = "avx2,fma")]
    pub(super) fn backward(&self, re: &mut [f32], im: &mut [f32], x: &mut [f32]) {
        let m = self.m;
        assert!(re.len() == m && im.len() == m && x.len() == 2 * m);
        // What the complex transform reads: imaginary part first.
        let swapped = x.as_chunks_mut::<2>().0;
        swapped[0] = [re[0], re[0]];
        let (sc, ss) = (&self.split[0][..m], &self.split[1][..m]);
        for k in 1..=m / 2 {
            let j = m - k;
            let (xr, xi, yr, yi) = (re[k], im[k], re[j], im[j]);
            let (er, ei) = (xr + yr, xi - yi);
            let (dr, di) = (xr - yr, xi + yi);
            // i * e^(+i pi k / m) * D
            let (c, s) = (sc[k], -ss[k]);
            let (tr, ti) = (-(dr * s + di * c), dr * c - di * s);
            swapped[k] = [ei + ti, er + tr];
            swapped[j] = [ti - ei, er - tr];
        }
        self.complex(swapped, re, im);
        for (x, (&odd, &even)) in swapped.iter_mut().zip(re.iter().zip(im.iter())) {
            *x = [even, odd];
        }
    }
}

/// Eight floats, last first.
///
/// # Safety
/// `at` has eight.
#[target_feature(enable = "avx2,fma")]
unsafe fn turned(at: *const f32) -> __m256 {
    // SAFETY: the caller's promise.
    unsafe { _mm256_permutevar8x32_ps(_mm256_loadu_ps(at), _mm256_setr_epi32(7, 6, 5, 4, 3, 2, 1, 0)) }
}

/// # Safety
/// `at` has room for eight.
#[target_feature(enable = "avx2,fma")]
unsafe fn put_turned(at: *mut f32, v: __m256) {
    // SAFETY: the caller's promise.
    unsafe { _mm256_storeu_ps(at, _mm256_permutevar8x32_ps(v, _mm256_setr_epi32(7, 6, 5, 4, 3, 2, 1, 0))) }
}

/// Real parts, then imaginary parts.
struct Bins {
    v: Vec<f32>,
    nonzero: bool,
}

impl Bins {
    fn zero() -> Self {
        Self { v: vec![0.0; 2 * LONG], nonzero: false }
    }
}

pub(super) struct Tail {
    response: Vec<Bins>,
    /// Spectra of the input, eight blocks each; `at` is the next to be written.
    ring: Vec<Bins>,
    at: usize,
    input: Vec<f32>,
    /// Blocks in `input`.
    filled: usize,
    heard: bool,
    output: Vec<f32>,
    sounds: bool,
}

/// The response's samples, read back from the title's partitions. None if
/// neighbours do not share their halves (to 50 dB): not one response cut up.
#[target_feature(enable = "avx2,fma")]
fn samples(partitions: &[(&[f32], &[f32])]) -> Option<Vec<f32>> {
    let mut out: Vec<f32> = vec![0.0; partitions.len() * BLOCK];
    let (mut all, mut off) = (0.0f64, 0.0f64);
    let mut x = vec![0.0; 2 * BLOCK];
    for (p, (re, im)) in partitions.iter().enumerate() {
        RealFft::short().backward(&mut re.to_vec(), &mut im.to_vec(), &mut x);
        // Halved spectra: 2 / 2048 where 1 / 2048 would undo the transform.
        if p > 0 {
            for (o, v) in out[(p - 1) * BLOCK..].iter().zip(&x[..BLOCK]) {
                all += f64::from(*o).powi(2);
                off += f64::from(o - v / BLOCK as f32).powi(2);
            }
        }
        for (o, v) in out[p * BLOCK..].iter_mut().zip(&x[BLOCK..]) {
            *o = v / BLOCK as f32;
        }
    }
    (off < all * 1e-5).then_some(out)
}

impl Tail {
    /// The part of the response from [`FIRST`] blocks on, and the title's
    /// partition [`FIRST`] without it: bins for the last short partition.
    /// None where that is not worth it.
    ///
    /// # Safety
    /// AVX2 and FMA.
    pub(super) unsafe fn new(partitions: &[(&[f32], &[f32])], nonzero: usize) -> Option<(Self, Vec<f32>, Vec<f32>)> {
        if partitions.len() < 3 * FIRST || nonzero < 3 * FIRST {
            return None;
        }
        // SAFETY: the caller's promise.
        unsafe {
            let h = samples(partitions)?;
            let mut last = vec![0.0; 2 * BLOCK];
            // Halved, as the title's.
            for (l, v) in last.iter_mut().zip(&h[(FIRST - 1) * BLOCK..FIRST * BLOCK]) {
                *l = 0.5 * v;
            }
            let (mut re, mut im) = (vec![0.0; BLOCK], vec![0.0; BLOCK]);
            RealFft::short().forward(&last, &mut re, &mut im);

            let count = h.len().div_ceil(LONG);
            let response: Vec<Bins> = (1..=count)
                .map(|q| {
                    let mut x = vec![0.0; 2 * LONG];
                    for (k, x) in x.iter_mut().enumerate() {
                        let lag = (q - 1) * LONG + k;
                        if lag >= LONG && lag < h.len() {
                            *x = h[lag] / (2 * LONG) as f32;
                        }
                    }
                    let mut bins = Bins::zero();
                    let (re, im) = bins.v.split_at_mut(LONG);
                    RealFft::long().forward(&x, re, im);
                    bins.nonzero = true;
                    bins
                })
                .collect();
            let tail = Self {
                ring: (0..response.len()).map(|_| Bins::zero()).collect(),
                response,
                at: 0,
                input: vec![0.0; 2 * LONG],
                filled: 0,
                heard: false,
                output: vec![0.0; 2 * LONG],
                sounds: false,
            };
            Some((tail, re, im))
        }
    }

    /// Takes the next block of input: called for each. [`Self::late`] is then
    /// the tail's part of the output for the same block.
    ///
    /// # Safety
    /// AVX2 and FMA.
    pub(super) unsafe fn block(&mut self, input: &[f32], heard: bool) {
        if self.filled == FIRST {
            // SAFETY: the caller's promise.
            unsafe { self.long_block() };
        }
        let at = self.filled * BLOCK;
        self.input[at..at + BLOCK].copy_from_slice(input);
        self.heard |= heard;
        self.filled += 1;
    }

    /// None if the tail is silent.
    pub(super) fn late(&self) -> Option<&[f32]> {
        let at = LONG + (self.filled - 1) * BLOCK;
        self.sounds.then(|| &self.output[at..at + BLOCK])
    }

    /// Eight blocks are in: the tail's output for the next eight.
    #[target_feature(enable = "avx2,fma")]
    fn long_block(&mut self) {
        let n = self.ring.len();
        let slot = &mut self.ring[self.at];
        slot.nonzero = std::mem::take(&mut self.heard);
        if slot.nonzero {
            let (re, im) = slot.v.split_at_mut(LONG);
            RealFft::long().forward(&self.input, re, im);
        }
        self.filled = 0;
        let mut sum = vec![0.0f32; 2 * LONG];
        let (re, im) = sum.split_at_mut(LONG);
        self.sounds = false;
        for (q, h) in self.response.iter().enumerate() {
            let x = &self.ring[(self.at + n - q) % n];
            if !x.nonzero || !h.nonzero {
                continue;
            }
            self.sounds = true;
            let ((xr, xi), (hr, hi)) = (x.v.split_at(LONG), h.v.split_at(LONG));
            for k in (0..LONG).step_by(8) {
                // SAFETY: all six hold LONG floats, a multiple of 8.
                unsafe {
                    let (a, b) = (_mm256_loadu_ps(xr.as_ptr().add(k)), _mm256_loadu_ps(xi.as_ptr().add(k)));
                    let (c, d) = (_mm256_loadu_ps(hr.as_ptr().add(k)), _mm256_loadu_ps(hi.as_ptr().add(k)));
                    let r = _mm256_fmadd_ps(a, c, _mm256_loadu_ps(re.as_ptr().add(k)));
                    let i = _mm256_fmadd_ps(a, d, _mm256_loadu_ps(im.as_ptr().add(k)));
                    _mm256_storeu_ps(re.as_mut_ptr().add(k), _mm256_fnmadd_ps(b, d, r));
                    _mm256_storeu_ps(im.as_mut_ptr().add(k), _mm256_fmadd_ps(b, c, i));
                }
            }
        }
        self.at = (self.at + 1) % n;
        if self.sounds {
            RealFft::long().backward(re, im, &mut self.output);
        }
    }
}
