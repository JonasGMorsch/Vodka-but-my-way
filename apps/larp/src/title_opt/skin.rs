//! `4e333f0`: the matrices a skeleton's skin is drawn with, one of three rows
//! per bone.
//!
//! The title goes bone by bone. A bone that was not posed is put to its parent
//! as the skeleton stands at rest, and how that is gets worked out anew each
//! time (`4da5ae0`: from two matrices to a turn, a move and a scale). Here
//! eight bones are done at once, by axis instead of by bone, which leaves out
//! nearly all moving of values within registers. The steps are the title's
//! in their order, so the results are too, to the bit.

use std::arch::x86_64::*;
use std::sync::atomic::{AtomicUsize, Ordering};

pub(super) static AS_WAS: AtomicUsize = AtomicUsize::new(0);

pub(super) type Skin = unsafe extern "win64" fn(*const Ask);

#[repr(C)]
pub(super) struct Ask {
    pub skeleton: *const u8,
    pub out: *mut [f32; 4],
    /// 1: against the skeleton at rest.
    pub kind: i32,
    /// Which bones, or null: all.
    pub bones: *const u16,
    pub count: u16,
    /// Bones of added parts go by the bone they are on.
    pub parts: u8,
    /// A matrix of zeros comes first.
    pub zeros: u8,
}

type V = __m256;
type V3 = [V; 3];
type V4 = [V; 4];

// Macros, not closures and `map`: those keep the values in memory, which
// takes longer than all that is done with them.

/// `[e; N]` with the number of each.
macro_rules! each {
    (3, $i:ident => $e:expr) => {
        [{ const $i: usize = 0; $e }, { const $i: usize = 1; $e }, { const $i: usize = 2; $e }]
    };
    (4, $i:ident => $e:expr) => {
        [{ const $i: usize = 0; $e }, { const $i: usize = 1; $e }, { const $i: usize = 2; $e }, { const $i: usize = 3; $e }]
    };
}

/// Rows to columns, in each half.
macro_rules! turn {
    ($a:expr, $b:expr, $c:expr, $d:expr) => {{
        let (a, b, c, d) = ($a, $b, $c, $d);
        let (ab, cd) = (_mm256_unpacklo_ps(a, b), _mm256_unpacklo_ps(c, d));
        let (ab2, cd2) = (_mm256_unpackhi_ps(a, b), _mm256_unpackhi_ps(c, d));
        // (Blends for two of four shuffles, which all want the same port.)
        let (m, m2) = (_mm256_shuffle_ps::<0x4e>(ab, cd), _mm256_shuffle_ps::<0x4e>(ab2, cd2));
        [
            _mm256_blend_ps::<0xcc>(ab, m),
            _mm256_blend_ps::<0x33>(cd, m),
            _mm256_blend_ps::<0xcc>(ab2, m2),
            _mm256_blend_ps::<0x33>(cd2, m2),
        ]
    }};
}

/// Row `i` and that of four bones on.
macro_rules! two {
    ($at:expr, $row:expr, $i:expr) => {
        _mm256_insertf128_ps::<1>(
            _mm256_castps128_ps256(_mm_loadu_ps($at[$i].add(4 * $row))),
            _mm_loadu_ps($at[$i + 4].add(4 * $row)),
        )
    };
}

/// The x, y, z, w of a row of eight bones.
macro_rules! across {
    ($at:expr, $row:expr) => {
        turn!(two!($at, $row, 0), two!($at, $row, 1), two!($at, $row, 2), two!($at, $row, 3))
    };
}

/// 1 / sqrt(v), as near as the title has it.
#[inline]
#[target_feature(enable = "avx2,fma")]
fn one_by_root(v: V) -> V {
    let half = _mm256_set1_ps(0.5);
    let r = _mm256_rsqrt_ps(v);
    let e = _mm256_fnmadd_ps(half, _mm256_mul_ps(_mm256_mul_ps(r, r), v), half);
    _mm256_fmadd_ps(e, r, r)
}

/// How bones are to their parents at rest (`none`: as those), put to where
/// the parents now are.
#[inline]
#[target_feature(enable = "avx2,fma")]
fn at_rest(m: &[V4; 4], a: &[V4; 4], none: V, (pq, pt, ps): (V4, V3, V3)) -> (V4, V3, V3) {
    let (zero, one, half) = (_mm256_setzero_ps(), _mm256_set1_ps(1.0), _mm256_set1_ps(0.5));
    // Where the bone's matrix takes to 0.
    let back = each!(3, I => {
        let xy = _mm256_fmadd_ps(m[I][1], m[3][1], _mm256_mul_ps(m[I][0], m[3][0]));
        _mm256_fnmsub_ps(m[I][2], m[3][2], xy)
    });
    let r = each!(3, J => each!(3, K => {
        let v = _mm256_fmadd_ps(a[1][K], m[1][J], _mm256_mul_ps(a[0][K], m[0][J]));
        _mm256_fmadd_ps(a[2][K], m[2][J], v)
    }));
    let t = each!(3, K => {
        let v = _mm256_fmadd_ps(a[1][K], back[1], _mm256_fmadd_ps(a[0][K], back[0], a[3][K]));
        _mm256_fmadd_ps(a[2][K], back[2], v)
    });
    // Lengths, and the turn alone.
    let long = each!(3, I => {
        let l = _mm256_fmadd_ps(r[I][1], r[I][1], _mm256_mul_ps(r[I][0], r[I][0]));
        _mm256_fmadd_ps(r[I][2], r[I][2], l)
    });
    let by = each!(3, I => one_by_root(long[I]));
    let n = each!(3, I => each!(3, K => _mm256_mul_ps(by[I], r[I][K])));
    let some = _mm256_add_ps(
        _mm256_add_ps(_mm256_mul_ps(long[0], long[0]), _mm256_mul_ps(long[1], long[1])),
        _mm256_add_ps(_mm256_mul_ps(long[2], long[2]), zero),
    );
    let some = _mm256_cmp_ps::<_CMP_NEQ_UQ>(some, zero);
    // The turn as a quaternion, by the greatest of its four.
    let (x, y, z) = (n[0][0], n[1][1], n[2][2]);
    let (zy, xz, yx) = (_mm256_add_ps(z, y), _mm256_add_ps(x, z), _mm256_add_ps(y, x));
    let trace = _mm256_add_ps(zy, x);
    let of = [_mm256_sub_ps(x, zy), _mm256_sub_ps(y, xz), _mm256_sub_ps(z, yx), trace];
    let of = each!(4, I => _mm256_add_ps(of[I], one));
    let s = [_mm256_add_ps(n[1][2], n[2][1]), _mm256_add_ps(n[2][0], n[0][2]), _mm256_add_ps(n[0][1], n[1][0])];
    let d = [_mm256_sub_ps(n[1][2], n[2][1]), _mm256_sub_ps(n[2][0], n[0][2]), _mm256_sub_ps(n[0][1], n[1][0])];
    let ways = [[of[0], s[2], s[1], d[0]], [s[2], of[1], s[0], d[1]], [s[1], s[0], of[2], d[2]], [d[0], d[1], d[2], of[3]]];
    let y_not_x = _mm256_cmp_ps::<_CMP_LT_OS>(x, y);
    let is_z = _mm256_and_ps(_mm256_cmp_ps::<_CMP_LT_OS>(x, z), _mm256_cmp_ps::<_CMP_LT_OS>(y, z));
    let is_w = _mm256_cmp_ps::<_CMP_LT_OS>(zero, trace);
    // (Chosen first, then worked out: one of each instead of four.)
    macro_rules! choose {
        ($a:expr, $b:expr, $c:expr, $d:expr) => {
            _mm256_blendv_ps(_mm256_blendv_ps(_mm256_blendv_ps($a, $b, y_not_x), $c, is_z), $d, is_w)
        };
    }
    let h = _mm256_mul_ps(one_by_root(choose!(of[0], of[1], of[2], of[3])), half);
    let q = each!(4, I => _mm256_mul_ps(h, choose!(ways[0][I], ways[1][I], ways[2][I], ways[3][I])));
    let l = _mm256_add_ps(
        _mm256_add_ps(_mm256_mul_ps(q[0], q[0]), _mm256_mul_ps(q[1], q[1])),
        _mm256_add_ps(_mm256_mul_ps(q[2], q[2]), _mm256_mul_ps(q[3], q[3])),
    );
    let l = one_by_root(l);
    let turned = _mm256_andnot_ps(none, some);
    let q = each!(4, I => _mm256_blendv_ps(if I == 3 { one } else { zero }, _mm256_mul_ps(q[I], l), turned));
    let scale = each!(3, I => {
        let c = _mm256_rcp_ps(by[I]);
        let v = _mm256_fnmadd_ps(_mm256_fmsub_ps(by[I], c, one), c, c);
        _mm256_mul_ps(ps[I], _mm256_blendv_ps(_mm256_and_ps(some, v), one, none))
    });
    // Put to the parent.
    let t = each!(3, I => _mm256_mul_ps(ps[I], _mm256_andnot_ps(none, t[I])));
    macro_rules! cross {
        ($v:expr, $i:expr) => {{
            const B: usize = ($i + 1) % 3;
            const C: usize = ($i + 2) % 3;
            _mm256_fnmadd_ps(pq[C], $v[B], _mm256_mul_ps(pq[B], $v[C]))
        }};
    }
    let once = each!(3, I => {
        let v = cross!(t, I);
        _mm256_add_ps(v, v)
    });
    let moved = each!(3, I => {
        let v = _mm256_fmadd_ps(pq[3], once[I], _mm256_add_ps(t[I], pt[I]));
        _mm256_add_ps(v, cross!(once, I))
    });
    let turn = [
        _mm256_fnmadd_ps(pq[2], q[1], _mm256_fmadd_ps(pq[1], q[2], _mm256_fmadd_ps(pq[0], q[3], _mm256_mul_ps(pq[3], q[0])))),
        _mm256_fmadd_ps(pq[2], q[0], _mm256_fmadd_ps(pq[1], q[3], _mm256_fnmadd_ps(pq[0], q[2], _mm256_mul_ps(pq[3], q[1])))),
        _mm256_fmadd_ps(pq[2], q[3], _mm256_fnmadd_ps(pq[1], q[0], _mm256_fmadd_ps(pq[0], q[1], _mm256_mul_ps(pq[3], q[2])))),
        _mm256_fnmadd_ps(pq[2], q[2], _mm256_fnmadd_ps(pq[1], q[1], _mm256_fnmadd_ps(pq[0], q[0], _mm256_mul_ps(pq[3], q[3])))),
    ];
    (turn, moved, scale)
}

/// The bones' rows: from the skeleton at rest (`m`) to where they now are.
#[inline]
#[target_feature(enable = "avx2,fma")]
fn rows(m: &[V4; 4], (q, t, s): (V4, V3, V3)) -> [V4; 3] {
    let one = _mm256_set1_ps(1.0);
    let two = each!(3, I => _mm256_add_ps(q[I], q[I]));
    let p = each!(3, I => _mm256_fmadd_ps(q[(I + 2) % 3], two[I], _mm256_mul_ps(two[(I + 1) % 3], q[3])));
    let n = each!(3, I => _mm256_fnmadd_ps(q[3], two[(I + 2) % 3], _mm256_mul_ps(q[(I + 1) % 3], two[I])));
    let d = each!(3, I => {
        let v = _mm256_fmsub_ps(q[(I + 1) % 3], two[(I + 1) % 3], one);
        _mm256_fnmsub_ps(two[(I + 2) % 3], q[(I + 2) % 3], v)
    });
    let turn = [[d[0], p[1], n[2]], [n[0], d[1], p[2]], [p[0], n[1], d[2]]];
    each!(3, K => {
        let (x, y, z) = (_mm256_mul_ps(turn[0][K], s[0]), _mm256_mul_ps(turn[1][K], s[1]), _mm256_mul_ps(turn[2][K], s[2]));
        [
            _mm256_fmadd_ps(z, m[0][2], _mm256_fmadd_ps(y, m[0][1], _mm256_mul_ps(m[0][0], x))),
            _mm256_fmadd_ps(z, m[1][2], _mm256_fmadd_ps(y, m[1][1], _mm256_mul_ps(m[1][0], x))),
            _mm256_fmadd_ps(z, m[2][2], _mm256_fmadd_ps(y, m[2][1], _mm256_mul_ps(m[2][0], x))),
            _mm256_fmadd_ps(z, m[3][2], _mm256_fmadd_ps(y, m[3][1], _mm256_fmadd_ps(x, m[3][0], t[K]))),
        ]
    })
}

pub(super) unsafe extern "win64" fn skin(ask: *const Ask) {
    // SAFETY: the title's argument, and its own code where it is another case.
    unsafe {
        if (*ask).kind != 1 || (*ask).parts == 1 || !eight_by_eight(&*ask) {
            let was: Skin = std::mem::transmute(AS_WAS.load(Ordering::Relaxed));
            was(ask);
        }
    }
}

/// False, and nothing written, if a bone is out of the skeleton's, or for so
/// few bones that one by one is quicker.
#[target_feature(enable = "avx2,fma")]
unsafe fn eight_by_eight(ask: &Ask) -> bool {
    // SAFETY: the skeleton's fields as the title reads them.
    unsafe {
        let skeleton = ask.skeleton;
        let int = |at: usize| skeleton.add(at).cast::<i32>().read();
        let pointer = |at: usize| skeleton.add(at).cast::<*const u8>().read();
        let pose = pointer(0);
        // Bones of the first part (the others' tables are elsewhere), of all,
        // and how many places a pose has.
        let (own, all, places) = (int(0x1d0) as isize, int(0x1d4) as isize, int(0x1d8) as isize);
        let part = pointer(0x18);
        let (rest, rest_added) = (part.add(0x30).cast::<*const f32>().read(), pointer(0x1a0).cast::<f32>());
        let (parents, parents_added) = (part.add(0x40).cast::<*const i16>().read(), pointer(0x198).cast::<i16>());
        let root = pose.offset(places * 0x30).cast::<f32>();
        let tables = pose.offset(places * 0x60 + 0x30);
        // Each bone's place, -1 if not posed; the bone it then goes by; and
        // whether it is hidden.
        let (place, by, hidden) =
            (tables.cast::<i16>(), tables.offset(2 * all).cast::<i16>(), tables.offset(4 * all).cast::<u32>());

        let count = if ask.bones.is_null() { all as usize } else { ask.count as usize };
        if count < 12 {
            return false;
        }
        if !ask.bones.is_null() && std::slice::from_raw_parts(ask.bones, count).iter().any(|&b| b as isize >= all) {
            return false;
        }
        let matrix =
            |bone: isize| if bone < own { rest.offset(16 * bone) } else { rest_added.offset(16 * (bone - own)) };
        let is_hidden = |bone: isize| hidden.offset(bone >> 5).read() >> (bone & 31) & 1 != 0;
        let placed = |place: i16| root.offset(12 * (place as isize + 1));

        let mut out = ask.out;
        if ask.zeros == 1 {
            out.cast::<[f32; 12]>().write([0.0; 12]);
            out = out.add(3);
        }
        let some_hidden = (0..(all + 31) >> 5).fold(0, |any, i| any | hidden.offset(i).read()) != 0;
        // The uppermost bone that is hidden with this one.
        let hidden_with = |mut bone: isize| {
            while bone != 0 {
                let up = if bone < own { parents.offset(bone) } else { parents_added.offset(bone - own) };
                let up = up.read() as isize;
                if !is_hidden(up) {
                    break;
                }
                bone = up;
            }
            bone
        };
        for first in (0..count).step_by(8) {
            let n = (count - first).min(8);
            let mut goes_by = [0isize; 8];
            let mut of = [rest; 8];
            let mut pose_of = [root; 8];
            // A bit for each bone.
            let (mut unposed, mut none, mut concealed) = (0, 0, 0);
            for i in 0..n {
                let bone = if ask.bones.is_null() { (first + i) as isize } else { ask.bones.add(first + i).read() as isize };
                goes_by[i] = bone;
                of[i] = matrix(bone);
            }
            if some_hidden {
                for i in 0..n {
                    if is_hidden(goes_by[i]) {
                        concealed |= 1 << i;
                        goes_by[i] = hidden_with(goes_by[i]);
                    }
                }
            }
            for i in 0..n {
                let at = place.offset(goes_by[i]).read();
                unposed |= ((at == -1) as i32) << i;
                pose_of[i] = placed(at);
            }
            let (mut one, mut other) = ([rest; 8], [rest; 8]);
            if unposed != 0 {
                // No branches on which: that has no pattern.
                for i in 0..n {
                    let parent = by.offset(goes_by[i]).read() as isize;
                    let is_none = parent == -1;
                    none |= (is_none as i32) << i;
                    let parent = std::hint::select_unpredictable(is_none, goes_by[i], parent);
                    one[i] = matrix(goes_by[i]);
                    other[i] = matrix(parent);
                    let at = placed(place.offset(parent).read());
                    pose_of[i] = std::hint::select_unpredictable(unposed >> i & 1 != 0, at, pose_of[i]);
                }
            }
            let each_bit = _mm256_setr_epi32(1, 2, 4, 8, 16, 32, 64, 128);
            macro_rules! mask {
                ($bits:expr) => {
                    _mm256_castsi256_ps(_mm256_cmpeq_epi32(_mm256_and_si256(_mm256_set1_epi32($bits), each_bit), each_bit))
                };
            }
            let q = across!(pose_of, 0);
            let [tx, ty, tz, _] = across!(pose_of, 1);
            let [sx, sy, sz, _] = across!(pose_of, 2);
            let mut now = (q, [tx, ty, tz], [sx, sy, sz]);
            if unposed != 0 {
                let one = each!(4, ROW => across!(one, ROW));
                let other = each!(4, ROW => across!(other, ROW));
                let (q, t, s) = at_rest(&one, &other, mask!(none), now);
                let unposed = mask!(unposed);
                now = (
                    each!(4, I => _mm256_blendv_ps(now.0[I], q[I], unposed)),
                    each!(3, I => _mm256_blendv_ps(now.1[I], t[I], unposed)),
                    each!(3, I => _mm256_blendv_ps(now.2[I], s[I], unposed)),
                );
            }
            let concealed = mask!(concealed);
            now.2 = each!(3, I => _mm256_andnot_ps(concealed, now.2[I]));
            let m = each!(4, ROW => across!(of, ROW));
            let r = rows(&m, now);
            // Bones 0 and 4, 1 and 5, 2 and 6, 3 and 7 of each row.
            let r = each!(3, I => turn!(r[I][0], r[I][1], r[I][2], r[I][3]));
            // Written in the bones' order: it may be memory of the graphics card.
            let mut eight = std::mem::MaybeUninit::<[[f32; 4]; 24]>::uninit();
            let to = if n == 8 { out } else { eight.as_mut_ptr().cast::<[f32; 4]>() }.cast::<f32>();
            macro_rules! put {
                ($half:literal, $($i:literal),*) => {$(
                    let at = to.add(12 * (4 * $half + $i));
                    _mm_storeu_ps(at, _mm256_extractf128_ps::<$half>(r[0][$i]));
                    _mm_storeu_ps(at.add(4), _mm256_extractf128_ps::<$half>(r[1][$i]));
                    _mm_storeu_ps(at.add(8), _mm256_extractf128_ps::<$half>(r[2][$i]));
                )*};
            }
            put!(0, 0, 1, 2, 3);
            put!(1, 0, 1, 2, 3);
            if n != 8 {
                std::ptr::copy_nonoverlapping(eight.as_ptr().cast::<[f32; 4]>(), out, 3 * n);
            }
            out = out.add(3 * n);
        }
        true
    }
}
