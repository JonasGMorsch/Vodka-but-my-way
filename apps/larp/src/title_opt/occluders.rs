//! `4de9760`: the triangles of one thing that hides others, made ready for the
//! title's own small depth picture.
//!
//! The title calls a large function (`4de98b0`) for each triangle, which for
//! many of them finds only that they face away. Here that is found for eight
//! at once, and the function is called for the others; the points before are
//! put to the picture two at a time. In the title's steps, so to the bit.

use std::arch::x86_64::*;
use std::sync::atomic::{AtomicUsize, Ordering};

pub(super) static AS_WAS: AtomicUsize = AtomicUsize::new(0);

pub(super) type Occluders =
    unsafe extern "win64" fn(*mut u8, *const [f32; 4], *const u8, i32, i32, u8);
/// Points to the picture: matrix, points, to where, how many.
type ToPicture = unsafe extern "win64" fn(*const u8, *const [f32; 4], *mut [f32; 4], i32);
/// One triangle: whether it is kept.
type Triangle =
    unsafe extern "win64" fn(*mut u8, *const [f32; 4], *const [f32; 4], *const [f32; 4], *mut u8, i32, i32) -> u8;

/// How many the picture has room for.
const ROOM: i32 = 0x700;

#[repr(C, align(32))]
struct Points([[f32; 4]; 256]);

pub(super) unsafe extern "win64" fn occluders(
    picture: *mut u8,
    points: *const [f32; 4],
    corners: *const u8,
    corner_count: i32,
    point_count: i32,
    cut_near: u8,
) {
    // SAFETY: the title's arguments, to its own code or to ours.
    unsafe {
        let had = picture.add(0xf8).cast::<i32>();
        // (Of less than eight triangles one by one is quicker.)
        if cut_near != 0 || had.read() > ROOM - 3 || corner_count < 24 || !(1..=256).contains(&point_count) {
            let was: Occluders = std::mem::transmute(AS_WAS.load(Ordering::Relaxed));
            return was(picture, points, corners, corner_count, point_count, cut_near);
        }
        eight_by_eight(picture, points, corners, corner_count as usize, point_count as usize);
    }
}

#[target_feature(enable = "avx2,fma")]
unsafe fn eight_by_eight(
    picture: *mut u8,
    points: *const [f32; 4],
    corners: *const u8,
    corner_count: usize,
    point_count: usize,
) {
    // SAFETY: as the title reads and writes them.
    unsafe {
        let to_picture: ToPicture = std::mem::transmute(super::small_cuts::at(0x4dea0f0));
        let triangle: Triangle = std::mem::transmute(super::small_cuts::at(0x4de98b0));

        let mut there = std::mem::MaybeUninit::<Points>::uninit();
        let there = there.as_mut_ptr().cast::<[f32; 4]>();
        let matrix = picture.add(0x60);
        let row = |i: usize| _mm256_broadcast_ps(&*matrix.add(16 * i).cast::<__m128>());
        let (m0, m1, m2, m3) = (row(0), row(1), row(2), row(3));
        let deep = _mm256_broadcast_ss(&*matrix.add(0x6c).cast::<f32>());
        let one = _mm256_set1_ps(1.0);
        let mut i = 0;
        // (The last ones the title's way: it does not read their fourth.)
        while i + 2 < point_count {
            let p = _mm256_loadu_ps(points.add(i).cast());
            let v = _mm256_fmadd_ps(_mm256_permute_ps::<0x00>(p), m0, m3);
            let v = _mm256_fmadd_ps(_mm256_permute_ps::<0x55>(p), m1, v);
            let v = _mm256_fmadd_ps(_mm256_permute_ps::<0xaa>(p), m2, v);
            let w = _mm256_permute_ps::<0xff>(v);
            let r = _mm256_rcp_ps(w);
            let r = _mm256_fnmadd_ps(_mm256_fmsub_ps(w, r, one), r, r);
            let r = _mm256_fnmadd_ps(_mm256_fmsub_ps(r, w, one), r, r);
            let v = _mm256_blend_ps::<0x44>(_mm256_mul_ps(r, v), _mm256_mul_ps(v, deep));
            _mm256_store_ps(there.add(i).cast(), v);
            i += 2;
        }
        to_picture(matrix, points.add(i), there.add(i), (point_count - i) as i32);

        let had = picture.add(0xf8).cast::<i32>();
        let first = had.read();
        let out = picture.offset(first as isize * 64 + 0xa900);
        let count = corner_count.div_ceil(3);
        let mut kept = 0;
        'all: for from in (0..count).step_by(8) {
            let n = (count - from).min(8);
            let corners = corners.add(3 * from);
            let mut of = [[there.cast_const(); 8]; 3];
            for i in 0..n {
                of[0][i] = there.add(corners.add(3 * i).read() as usize);
                of[1][i] = there.add(corners.add(3 * i + 1).read() as usize);
                of[2][i] = there.add(corners.add(3 * i + 2).read() as usize);
            }
            // x and y of the eight triangles' corner.
            macro_rules! xy {
                ($of:expr) => {{
                    macro_rules! two {
                        ($a:literal, $b:literal) => {
                            _mm_castpd_ps(_mm_loadh_pd(_mm_load_sd($of[$a].cast()), $of[$b].cast()))
                        };
                    }
                    let a = _mm256_insertf128_ps::<1>(_mm256_castps128_ps256(two!(0, 1)), two!(4, 5));
                    let b = _mm256_insertf128_ps::<1>(_mm256_castps128_ps256(two!(2, 3)), two!(6, 7));
                    (_mm256_shuffle_ps::<0x88>(a, b), _mm256_shuffle_ps::<0xdd>(a, b))
                }};
            }
            let ((x0, y0), (x1, y1), (x2, y2)) = (xy!(of[0]), xy!(of[1]), xy!(of[2]));
            let area = _mm256_fmsub_ps(
                _mm256_sub_ps(x0, x1),
                _mm256_sub_ps(y2, y0),
                _mm256_mul_ps(_mm256_sub_ps(y0, y1), _mm256_sub_ps(x2, x0)),
            );
            let faces = _mm256_cmp_ps::<_CMP_NLE_US>(area, _mm256_setzero_ps());
            let mut faces = _mm256_movemask_ps(faces) as u32 & ((1 << n) - 1);
            while faces != 0 {
                let i = faces.trailing_zeros() as usize;
                faces &= faces - 1;
                kept += triangle(picture, of[0][i], of[1][i], of[2][i], out, kept, first) as i32;
                if first + kept >= ROOM {
                    break 'all;
                }
            }
        }
        had.write(had.read() + kept);
    }
}
