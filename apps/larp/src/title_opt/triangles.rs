//! `4da09d0`: which triangle a point is in, and its weights there; the nearest
//! where it is in none. (For many points at once: `small_cuts::find_eight`.)
//!
//! The title takes the triangles one by one; here it is eight, with its sums
//! in its order, so to the bit. Only one that beats the best before its eight
//! is looked at further.

use std::arch::x86_64::*;
use std::sync::atomic::{AtomicUsize, Ordering};

pub(super) static AS_WAS: AtomicUsize = AtomicUsize::new(0);

/// Kind, point, the triangles (how many at 4, their rows at 8), the weights:
/// three times the triangle's number, or -1.
pub(super) type Find = unsafe extern "win64" fn(u32, *const [f32; 4], *const u8, *mut [f32; 4]) -> u32;

pub(super) unsafe extern "win64" fn find(kind: u32, point: *const [f32; 4], of: *const u8, weights: *mut [f32; 4]) -> u32 {
    // SAFETY: the title's arguments, to its own code or to ours.
    unsafe {
        let count = of.add(4).cast::<i32>().read();
        // (The title takes some 4 ns a triangle: of a few it is as quick.)
        if kind & !2 != 0 || count < 16 {
            let was: Find = std::mem::transmute(AS_WAS.load(Ordering::Relaxed));
            return was(kind, point, of, weights);
        }
        by_eight(point, of.add(8).cast::<*const f32>().read_unaligned(), count as usize, weights)
    }
}

#[target_feature(enable = "avx2,fma")]
unsafe fn by_eight(point: *const [f32; 4], rows: *const f32, count: usize, weights: *mut [f32; 4]) -> u32 {
    // SAFETY: `count` triangles of three rows of four, as the title reads them.
    unsafe {
        let p = *point;
        let zero = _mm256_setzero_ps();
        let (px, py, pz) = (_mm256_set1_ps(p[0]), _mm256_set1_ps(p[1]), _mm256_set1_ps(p[2]));
        // The title's fourth weight: 0, with some sign or nowhere.
        let fourth = 0f32.mul_add(p[2], 0f32.mul_add(p[1], 0.0 * p[0]));
        let mut best = f32::MIN;
        let mut below = 3;
        let mut which = u32::MAX;
        let mut kept = [0f32; 4];
        let mut w = [[0f32; 8]; 4];
        let mut from = 0;
        while from < count {
            let n = (count - from).min(8);
            let row = rows.add(12 * from);
            // One row of the eight triangles against the point.
            macro_rules! against {
                ($r:literal) => {{
                    macro_rules! two {
                        ($a:literal) => {{
                            let low = if $a < n { _mm_loadu_ps(row.add(12 * $a + 4 * $r)) } else { _mm_setzero_ps() };
                            let high = if $a + 4 < n { _mm_loadu_ps(row.add(12 * ($a + 4) + 4 * $r)) } else { _mm_setzero_ps() };
                            _mm256_insertf128_ps::<1>(_mm256_castps128_ps256(low), high)
                        }};
                    }
                    let (a, b, c, d) = (two!(0), two!(1), two!(2), two!(3));
                    let (ab, cd) = (_mm256_unpacklo_ps(a, b), _mm256_unpacklo_ps(c, d));
                    let (abz, cdz) = (_mm256_unpackhi_ps(a, b), _mm256_unpackhi_ps(c, d));
                    let x = _mm256_shuffle_ps::<0x44>(ab, cd);
                    let y = _mm256_shuffle_ps::<0xee>(ab, cd);
                    let z = _mm256_shuffle_ps::<0x44>(abz, cdz);
                    _mm256_fmadd_ps(z, pz, _mm256_fmadd_ps(y, py, _mm256_mul_ps(x, px)))
                }};
            }
            let (a, b, c) = (against!(0), against!(1), against!(2));
            let least = _mm256_min_ps(_mm256_min_ps(a, b), c);
            let better = _mm256_cmp_ps::<_CMP_LT_OQ>(_mm256_set1_ps(best), least);
            let mut better = _mm256_movemask_ps(better) as u32 & ((1 << n) - 1);
            if better != 0 {
                // (What is not a number counts by its sign, as in the title.)
                macro_rules! minus {
                    ($v:expr) => {
                        _mm256_movemask_ps(_mm256_and_ps($v, _mm256_cmp_ps::<_CMP_NEQ_UQ>($v, zero))) as u32
                    };
                }
                let minus = [minus!(a), minus!(b), minus!(c)];
                _mm256_storeu_ps(w[0].as_mut_ptr(), a);
                _mm256_storeu_ps(w[1].as_mut_ptr(), b);
                _mm256_storeu_ps(w[2].as_mut_ptr(), c);
                _mm256_storeu_ps(w[3].as_mut_ptr(), least);
                while better != 0 {
                    let i = better.trailing_zeros() as usize;
                    better &= better - 1;
                    let these = (minus[0] >> i & 1) + (minus[1] >> i & 1) + (minus[2] >> i & 1);
                    if best < w[3][i] && these <= below {
                        (best, below) = (w[3][i], these);
                        which = 3 * (from + i) as u32;
                        kept = [w[0][i], w[1][i], w[2][i], fourth];
                    }
                }
            }
            from += 8;
        }
        *weights = kept;
        which
    }
}
