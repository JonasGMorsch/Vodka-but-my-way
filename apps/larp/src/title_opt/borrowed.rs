//! Five of the title's functions as larp-more-better 0.9.1 has rewritten them (`crates/larp-recomp`: `occlusion.rs`, `xbox_rip_w1.rs`,
//! `xbox_rip_w2.rs`, `lookup.rs`; GPL-3.0-or-later, as this is). Its own switches leave most of them off. Taken are those that gave the same to the
//! bit AND were quicker on a Haswell Xeon at 2.30 GHz, held against the title's own code off the game (12/27, `runners/lmb-bench`):
//!
//! - `0x01` `5283bf0`, a large triangle put into the title's own small depth picture: 160 -> 127 ns.
//! - `0x02` `4de98b0`, one triangle made ready for it, together with `4de9760` 1.2 times as quick.
//! - `0x04` `4e3c0e0`, whether a box lies behind that picture: 31 -> 23 ns, 40 -> 33, large ones 183 -> 168.
//! - `0x08` `1d7580`, whether a set of shaders has a parameter: 117 -> 82 ns.
//! - `0x10` `4e8f440`, a thing's part by its number: 10.3 -> 6.4 ns.
//!
//! Not taken, by the same measure: `4e94350` (a box cut by the view: 5 to 8 % slower), `52836e0` (small triangles: 4 to 6 % slower), `4da5ae0` and
//! `4da5740` (poses: 4 to 7 % quicker in the cache, and it writes past the cache).
//!
//! `LARP_TITLE_BORROWED=<bits>` (all; live, for tests): a function whose bit is not set runs the title's code.

use hustler_pc::render::live::Live;
use std::arch::x86_64::*;
use std::sync::atomic::{AtomicUsize, Ordering};

static WANTED: Live = Live::new("LARP_TITLE_BORROWED");

pub(super) static LARGE_AS_WAS: AtomicUsize = AtomicUsize::new(0);
pub(super) static TRIANGLE_AS_WAS: AtomicUsize = AtomicUsize::new(0);
pub(super) static BEHIND_AS_WAS: AtomicUsize = AtomicUsize::new(0);
pub(super) static PARAMETER_AS_WAS: AtomicUsize = AtomicUsize::new(0);
pub(super) static COMPONENT_AS_WAS: AtomicUsize = AtomicUsize::new(0);

pub(super) type Large = unsafe extern "win64" fn(*const u16, i32, *const u8, *mut f32, *const [f32; 4]);
pub(super) type OneTriangle = unsafe extern "win64" fn(*mut u8, *const [f32; 4], *const [f32; 4], *const [f32; 4], *mut u8, i32, i32) -> u64;
pub(super) type Behind = unsafe extern "win64" fn(usize, usize) -> u64;
pub(super) type Parameter = unsafe extern "win64" fn(*const *const *const u8, u16, u32) -> u64;
pub(super) type Component = unsafe extern "win64" fn(usize, u32) -> usize;

/// Whether the function of this bit is ours at the moment.
#[inline(always)]
fn ours(bit: u64) -> bool {
    WANTED.get().is_none_or(|bits| bits & bit != 0)
}

macro_rules! or_as_it_was {
    ($bit:literal, $was:ident: $kind:ty, $($a:expr),*) => {
        if !ours($bit) {
            let was: $kind = std::mem::transmute($was.load(Ordering::Relaxed));
            return was($($a),*);
        }
    };
}

/// Calls as the game makes them, written down for a bench off the game: what is quicker hangs on what comes in.
///
/// `LARP_TITLE_TAKE=1` (live) with `LARP_TITLE_TAKE_TO=<file>`: the first [`ENOUGH`] calls of each function from then on. One record: which (1 to 5),
/// how many bytes (32 bits each), the bytes.
pub(super) mod take {
    use super::*;
    use std::sync::{Mutex, atomic::AtomicU32};

    static WANTED: Live = Live::new("LARP_TITLE_TAKE");
    pub(super) const ENOUGH: u32 = 20_000;
    static HAD: [AtomicU32; 6] = [const { AtomicU32::new(0) }; 6];
    static ALL: Mutex<Vec<u8>> = Mutex::new(Vec::new());

    #[inline(always)]
    pub(super) fn on(which: usize) -> bool {
        WANTED.get().is_some_and(|n| n == 1) && HAD[which].load(Ordering::Relaxed) < ENOUGH
    }

    #[cold]
    pub(super) fn put(which: usize, bytes: impl FnOnce(&mut Vec<u8>)) {
        let mut all = ALL.lock().unwrap_or_else(|e| e.into_inner());
        if HAD[which].fetch_add(1, Ordering::Relaxed) >= ENOUGH {
            return;
        }
        all.extend((which as u32).to_le_bytes());
        let at = all.len();
        all.extend([0; 4]);
        bytes(&mut all);
        let long = (all.len() - at - 4) as u32;
        all[at..at + 4].copy_from_slice(&long.to_le_bytes());
        if HAD[1..].iter().all(|n| n.load(Ordering::Relaxed) >= ENOUGH) || all.len() > 1 << 30 {
            if let Some(to) = std::env::var_os("LARP_TITLE_TAKE_TO") {
                let said = std::fs::write(&to, &*all);
                tracing::info!("title calls written down: {} MB, {said:?}", all.len() >> 20);
            }
            HAD.iter().for_each(|n| n.store(ENOUGH, Ordering::Relaxed));
            *all = Vec::new();
        }
    }

    /// # Safety
    /// They are there.
    pub(super) unsafe fn more(to: &mut Vec<u8>, from: usize, bytes: usize) {
        // SAFETY: the caller's.
        to.extend_from_slice(unsafe { std::slice::from_raw_parts(from as *const u8, bytes) });
    }

    /// The picture and the eye the last box was held against.
    static EYE: Mutex<[u8; 68]> = Mutex::new([0; 68]);

    /// # Safety
    /// As the title's function.
    pub(super) unsafe fn a_box(low: usize, high: usize) {
        put(3, |to| {
            // SAFETY: what the function reads.
            unsafe {
                more(to, low, 16);
                more(to, high, 16);
                let mut eye = [0; 68];
                eye[..64].copy_from_slice(std::slice::from_raw_parts((super::super::small_cuts::at(HIZ_CAMERA)) as *const u8, 64));
                eye[64..].copy_from_slice(std::slice::from_raw_parts((super::super::small_cuts::at(HIZ_DEPTH_SCALE)) as *const u8, 4));
                let mut last = EYE.lock().unwrap_or_else(|e| e.into_inner());
                if *last != eye {
                    *last = eye;
                    to.extend(eye);
                    let view = (super::super::small_cuts::at(HIZ_VIEWS) as *const usize).read();
                    more(to, ((view + 0x1d50) as *const usize).read(), 0x400 * 36);
                }
            }
        });
    }
}

// (Each: the title's arguments, to its own code or to what is held to do the same.)

pub(super) unsafe extern "win64" fn large_hook(ids: *const u16, count: i32, triangles: *const u8, depth: *mut f32, corner: *const [f32; 4]) {
    // SAFETY: the title's arguments.
    unsafe {
        if take::on(1) && count > 0 {
            take::put(1, |to| {
                take::more(to, corner as usize, 16);
                for i in 0..count as usize {
                    take::more(to, triangles as usize + usize::from(ids.add(i).read()) * 64, 64);
                }
            });
        }
        or_as_it_was!(0x01, LARGE_AS_WAS: Large, ids, count, triangles, depth, corner);
        large_triangles(ids, count, triangles, depth, corner)
    }
}

pub(super) unsafe extern "win64" fn triangle_hook(
    graph: *mut u8,
    a: *const [f32; 4],
    b: *const [f32; 4],
    c: *const [f32; 4],
    out: *mut u8,
    at: i32,
    first: i32,
) -> u64 {
    // SAFETY: the title's arguments.
    unsafe {
        if take::on(2) {
            take::put(2, |to| {
                take::more(to, graph as usize + GRAPH_Z_THRESH_OFF, 8);
                [a, b, c].into_iter().for_each(|p| take::more(to, p as usize, 16));
            });
        }
        or_as_it_was!(0x02, TRIANGLE_AS_WAS: OneTriangle, graph, a, b, c, out, at, first);
        one_triangle(graph, a, b, c, out, at, first)
    }
}

pub(super) unsafe extern "win64" fn behind_hook(low: usize, high: usize) -> u64 {
    // SAFETY: the title's arguments.
    unsafe {
        if take::on(3) {
            take::a_box(low, high);
        }
        or_as_it_was!(0x04, BEHIND_AS_WAS: Behind, low, high);
        u64::from(behind(low, high))
    }
}

pub(super) unsafe extern "win64" fn parameter_hook(sets: *const *const *const u8, count: u16, key: u32) -> u64 {
    // SAFETY: the title's arguments.
    unsafe {
        if take::on(4) {
            take::put(4, |to| {
                to.extend(key.to_le_bytes());
                for i in 0..usize::from(count) {
                    let table = sets.add(i).read().read().add(0xc98).cast::<usize>().read() + 8;
                    let n = ((table + 3) as *const u8).read();
                    to.extend(u32::from(n).to_le_bytes());
                    take::more(to, table + usize::from(((table + 14) as *const u16).read_unaligned()), usize::from(n) * 8);
                }
            });
        }
        or_as_it_was!(0x08, PARAMETER_AS_WAS: Parameter, sets, count, key);
        u64::from(shader_parameter(sets, count, key))
    }
}

pub(super) unsafe extern "win64" fn component_hook(list: usize, key: u32) -> usize {
    // SAFETY: the title's arguments.
    unsafe {
        if take::on(5) {
            take::put(5, |to| {
                to.extend(key.to_le_bytes());
                take::more(to, list + 8, 8);
                let mut node: usize = rd(list, 0);
                while node != 0 {
                    let part: usize = rd(node, 0);
                    let number: IdentifyFn = std::mem::transmute(rd::<usize>(rd::<usize>(part, 0), 8));
                    to.extend(number(part).to_le_bytes());
                    node = rd(node, 8);
                }
            });
        }
        or_as_it_was!(0x10, COMPONENT_AS_WAS: Component, list, key);
        component(list, key)
    }
}

// From here on theirs, but for the counters, which are left out. -------------

const GRAPH_COUNTS_LARGE_OFF: usize = 0x00;
const GRAPH_COUNTS_SMALL_OFF: usize = 0x30;
const GRAPH_Z_THRESH_OFF: usize = 0xf0;
const GRAPH_FLAGS_OFF: usize = 0xf4;
const GRAPH_TILE_LISTS_OFF: usize = 0xfc;
const GRAPH_TILE_STRIDE: usize = 0xe00;

const HIZ_CAMERA: usize = 0x7528e90;
const HIZ_DEPTH_SCALE: usize = 0x7528f50;
const HIZ_VIEWS: usize = 0x928e5e0;
const HIZ_TILES_WIDE: f32 = 64.0;
const HIZ_TILES_HIGH: f32 = 36.0;
const ONE_BITS: u32 = 0x3f80_0000;
const HALF_BITS: u32 = 0x3f00_0000;
const SIGN_BIT: u32 = 0x8000_0000;
const MIN_NORMAL_BITS: u32 = 0x0080_0000;
const ABS_BITS: u32 = 0x7fff_ffff;

const PAGE_BYTES: usize = 4096;
const SHADER_PARAM_PAIR_BYTES: usize = 8;
const SHADER_PARAM_LANES: u32 = 8;
const SHADER_PARAM_BLOCK_BYTES: usize = SHADER_PARAM_PAIR_BYTES * SHADER_PARAM_LANES as usize;


type IdentifyFn = unsafe extern "win64" fn(usize) -> u32;

#[inline(always)]
unsafe fn rd<T: Copy>(base: usize, off: usize) -> T {
    unsafe { (base.wrapping_add(off) as *const T).read_unaligned() }
}

#[inline]
#[target_feature(enable = "avx2,fma")]
unsafe fn ld(base: usize, off: usize) -> __m128 {
    unsafe { _mm_loadu_ps(base.wrapping_add(off) as *const f32) }
}

#[inline]
#[target_feature(enable = "avx2,fma")]
unsafe fn splat_at(base: usize, off: usize) -> __m128 {
    unsafe { _mm_set1_ps(rd(base, off)) }
}

#[inline]
#[target_feature(enable = "avx2,fma")]
fn splat_bits(bits: u32) -> __m128 {
    _mm_castsi128_ps(_mm_set1_epi32(bits as i32))
}

#[inline]
#[target_feature(enable = "avx2,fma")]
fn lane<const L: i32>(v: __m128) -> __m128 {
    match L {
        0 => _mm_broadcastss_ps(v),
        1 => _mm_shuffle_ps::<0x55>(v, v),
        2 => _mm_shuffle_ps::<0xaa>(v, v),
        _ => _mm_shuffle_ps::<0xff>(v, v),
    }
}

#[target_feature(enable = "avx2,fma")]
#[inline]
unsafe fn rcp_nr2_ps(x: __m128, one: __m128) -> __m128 {
    // Keep the signs of propagated NaNs identical to the retail NR steps.
    // Negating an operand before an ordinary FMA can flip the payload sign.
    let mut result = x;
    unsafe {
        core::arch::asm!(
            "vrcpps {r}, {x}",
            "vmovaps {tmp}, {r}",
            "vfmsub213ps {tmp}, {x}, {one}",
            "vfnmadd132ps {tmp}, {r}, {r}",
            "vfmsub213ps {x}, {tmp}, {one}",
            "vfnmadd132ps {x}, {tmp}, {tmp}",
            x = inout(xmm_reg) result,
            one = in(xmm_reg) one,
            r = out(xmm_reg) _,
            tmp = out(xmm_reg) _,
            options(nomem, nostack)
        );
    }
    result
}

// (The order of the operands is the title's: with another the sign of a number that is none comes out otherwise.)
#[inline]
#[target_feature(enable = "avx2,fma")]
unsafe fn slope_numerator(mut a: __m128, b: __m128, c: __m128) -> __m128 {
    unsafe {
        core::arch::asm!(
            "vfmsub213ps {a}, {b}, {c}",
            a = inout(xmm_reg) a,
            b = in(xmm_reg) b,
            c = in(xmm_reg) c,
            options(nomem, nostack)
        );
    }
    a
}

#[target_feature(enable = "avx2,fma")]
#[inline]
unsafe fn has_pixel_coverage_avx2(c: __m128, a: __m128, b: __m128, bbox: __m128) -> bool {
    let two = _mm_set1_ps(2.0);
    // Exact retail check at +0x4de9f31: vshufps(bbox, bbox, 0xfe) - bbox <= 2.0 on lanes 0..1.
    let diff = _mm_sub_ps(_mm_shuffle_ps::<0xfe>(bbox, bbox), bbox);
    let cmp = _mm_cmp_ps::<_CMP_LE_OS>(diff, two);
    if (!_mm_movemask_ps(cmp) & 3) != 0 {
        return true;
    }

    let sub_y = _mm_set_ps(0.5, 0.5, 0.0, 0.0);
    let sub_x = _mm_set_ps(0.5, 0.0, 0.5, 0.0);
    let sign = _mm_set1_ps(-0.0);
    let sign256 = _mm256_set1_ps(-0.0);

    let a0 = _mm_shuffle_ps::<0x00>(a, a);
    let a1 = _mm_shuffle_ps::<0x55>(a, a);
    let a2 = _mm_shuffle_ps::<0xaa>(a, a);
    let b0 = _mm_shuffle_ps::<0x00>(b, b);
    let b1 = _mm_shuffle_ps::<0x55>(b, b);
    let b2 = _mm_shuffle_ps::<0xaa>(b, b);

    let off0_128 = _mm_fnmadd_ps(sub_x, b0, _mm_mul_ps(a0, sub_y));
    let off1_128 = _mm_fnmadd_ps(sub_x, b1, _mm_mul_ps(a1, sub_y));
    let off2_128 = _mm_fnmadd_ps(sub_x, b2, _mm_mul_ps(a2, sub_y));

    let mut off0 = _mm256_set_m128(off0_128, off0_128);
    let mut off1 = _mm256_set_m128(off1_128, off1_128);
    let mut off2 = _mm256_set_m128(off2_128, off2_128);

    let neg_b_128 = _mm_xor_ps(b, sign);
    let neg_b = _mm256_set_m128(neg_b_128, neg_b_128);

    let bx = _mm_shuffle_ps::<0x00>(bbox, bbox);
    let by = _mm_shuffle_ps::<0xaa>(bbox, bbox);
    let base_128 = _mm_fnmadd_ps(b, bx, _mm_fmadd_ps(by, a, c));
    let base = _mm256_set_m128(base_128, base_128);
    let q01 = _mm256_fmadd_ps(
        neg_b,
        _mm256_set_ps(1.0, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0),
        base,
    );

    let e0 = _mm256_shuffle_ps::<0x00>(q01, q01);
    let e1 = _mm256_shuffle_ps::<0x55>(q01, q01);
    let e2 = _mm256_shuffle_ps::<0xaa>(q01, q01);

    // Row 0
    let m0 = _mm256_cmp_ps::<_CMP_LT_OS>(_mm256_xor_ps(off0, sign256), e0);
    let m1 = _mm256_cmp_ps::<_CMP_LT_OS>(_mm256_xor_ps(off1, sign256), e1);
    let m2 = _mm256_cmp_ps::<_CMP_LT_OS>(_mm256_xor_ps(off2, sign256), e2);
    if _mm256_testz_ps(_mm256_and_ps(m1, m2), m0) == 0 {
        return true;
    }

    let neg_a = _mm_xor_ps(a, sign);
    let da0 = _mm256_broadcastss_ps(neg_a);
    let da1 = _mm256_broadcastss_ps(_mm_shuffle_ps::<0x55>(neg_a, neg_a));
    let da2 = _mm256_broadcastss_ps(_mm_shuffle_ps::<0xaa>(neg_a, neg_a));

    // Row 1
    off0 = _mm256_sub_ps(da0, off0);
    off1 = _mm256_sub_ps(da1, off1);
    off2 = _mm256_sub_ps(da2, off2);
    let m0 = _mm256_cmp_ps::<_CMP_LT_OS>(off0, e0);
    let m1 = _mm256_cmp_ps::<_CMP_LT_OS>(off1, e1);
    let m2 = _mm256_cmp_ps::<_CMP_LT_OS>(off2, e2);
    if _mm256_testz_ps(_mm256_and_ps(m1, m2), m0) == 0 {
        return true;
    }

    // Row 2
    off0 = _mm256_add_ps(off0, da0);
    off1 = _mm256_add_ps(off1, da1);
    off2 = _mm256_add_ps(off2, da2);
    let m0 = _mm256_cmp_ps::<_CMP_LT_OS>(off0, e0);
    let m1 = _mm256_cmp_ps::<_CMP_LT_OS>(off1, e1);
    let m2 = _mm256_cmp_ps::<_CMP_LT_OS>(off2, e2);
    if _mm256_testz_ps(_mm256_and_ps(m1, m2), m0) == 0 {
        return true;
    }

    // Row 3
    off0 = _mm256_add_ps(off0, da0);
    off1 = _mm256_add_ps(off1, da1);
    off2 = _mm256_add_ps(off2, da2);
    let m0 = _mm256_cmp_ps::<_CMP_LT_OS>(off0, e0);
    let m1 = _mm256_cmp_ps::<_CMP_LT_OS>(off1, e1);
    let m2 = _mm256_cmp_ps::<_CMP_LT_OS>(off2, e2);
    _mm256_testz_ps(_mm256_and_ps(m1, m2), m0) == 0
}

macro_rules! setup_and_bin_triangle_avx2 {
    ($graph:expr, $v0:expr, $v1:expr, $v2:expr, $tri_out_base:expr, $local_tri_idx:expr, $base_tri_idx:expr) => {{
        let graph: *mut u8 = $graph;
        let v0: __m128 = $v0;
        let v1: __m128 = $v1;
        let v2: __m128 = $v2;
        let tri_out_base: *mut u8 = $tri_out_base;
        let local_tri_idx: i32 = $local_tri_idx;
        let base_tri_idx: i32 = $base_tri_idx;
        'bin: {
            let zero = _mm_setzero_ps();
            let t0 = _mm_unpacklo_ps(v0, v2); // [x0, x2, y0, y2]
            let t1 = _mm_unpacklo_ps(v1, zero); // [x1,  0, y1,  0]
            let xs = _mm_unpacklo_ps(t0, t1); // [x0, x1, x2,  0]
            let ys = _mm_unpackhi_ps(t0, t1); // [y0, y1, y2,  0]

            let dx = _mm_sub_ps(xs, _mm_shuffle_ps::<0xc9>(xs, xs)); // [x0-x1, x1-x2, x2-x0, 0]
            let dy = _mm_sub_ps(ys, _mm_shuffle_ps::<0xc9>(ys, ys)); // [y0-y1, y1-y2, y2-y0, 0]

            let dy0 = _mm_shuffle_ps::<0x00>(dy, dy);
            let dx2 = _mm_shuffle_ps::<0xaa>(dx, dx);
            let dy2 = _mm_shuffle_ps::<0xaa>(dy, dy);
            let dx0 = _mm_shuffle_ps::<0x00>(dx, dx);
            // area = (x0-x1)*(y2-y0) - (y0-y1)*(x2-x0)
            let area = _mm_fmsub_ps(dx0, dy2, _mm_mul_ps(dy0, dx2));
            let area_nle = _mm_cmp_ps::<_CMP_NLE_US>(area, zero);
            if _mm_testz_ps(area_nle, area_nle) != 0 {
                break 'bin 0u32;
            }

            let flags = unsafe { (graph.add(GRAPH_FLAGS_OFF) as *const u32).read() };
            let vmin = _mm_min_ps(_mm_min_ps(v0, v1), v2);
            let floor_min = _mm_round_ps::<0x01>(vmin);
            let vmax = _mm_max_ps(_mm_max_ps(v0, v1), v2);
            let extent = _mm_sub_ps(vmax, floor_min);
            let size_v = _mm_max_ss(extent, _mm_movehdup_ps(extent));
            let size = _mm_cvtss_f32(size_v);

            // Retail: `vucomiss 4.0, size; adc esi, -1` -> small iff `4.0 >= size` (not NaN).
            let is_small = 4.0_f32 >= size;

            // Retail: `vucomiss 2.0, size; jb setup` -> tiny-cull iff `2.0 >= size` (not NaN).
            let is_tiny = 2.0_f32 >= size;
            if is_tiny {
                if flags & 1 != 0 {
                    let z_thresh = unsafe { (graph.add(GRAPH_Z_THRESH_OFF) as *const f32).read() };
                    let z0 = _mm_cvtss_f32(_mm_castpd_ps(_mm_shuffle_pd::<1>(
                        _mm_castps_pd(v0),
                        _mm_castps_pd(v0),
                    )));
                    let z1 = _mm_cvtss_f32(_mm_castpd_ps(_mm_shuffle_pd::<1>(
                        _mm_castps_pd(v1),
                        _mm_castps_pd(v1),
                    )));
                    let z2 = _mm_cvtss_f32(_mm_castpd_ps(_mm_shuffle_pd::<1>(
                        _mm_castps_pd(v2),
                        _mm_castps_pd(v2),
                    )));
                    if z0 > z_thresh && z1 > z_thresh && z2 > z_thresh {
                        break 'bin 0u32;
                    }
                }
                if flags & 2 != 0 {
                    let half = _mm_set1_ps(0.5);
                    let r0 = _mm_round_ps::<0x03>(_mm_add_ps(half, v0));
                    let r1 = _mm_round_ps::<0x03>(_mm_add_ps(v1, half));
                    if (!_mm_movemask_ps(_mm_cmp_ps::<_CMP_EQ_OQ>(r0, r1)) & 3) == 0 {
                        let r2 = _mm_round_ps::<0x03>(_mm_add_ps(half, v2));
                        if (!_mm_movemask_ps(_mm_cmp_ps::<_CMP_EQ_OQ>(r2, r1)) & 3) == 0 {
                            break 'bin 0u32;
                        }
                    }
                }
            }

            let one = _mm_set1_ps(1.0);
            let sign = _mm_set1_ps(-0.0);

            // Collect [z0, z1, z2, 0] and compute 1/z via exact retail vrcpps + 2x NR.
            let zs = _mm_unpacklo_ps(_mm_unpackhi_ps(v0, v2), _mm_unpackhi_ps(v1, zero));
            let inv_z = unsafe { rcp_nr2_ps(zs, one) };

            let dz = _mm_sub_ps(inv_z, _mm_shuffle_ps::<0xc9>(inv_z, inv_z));
            let dz0 = _mm_shuffle_ps::<0x00>(dz, dz);
            let dz2 = _mm_shuffle_ps::<0xaa>(dz, dz);

            let num_x = unsafe { slope_numerator(dy0, dz2, _mm_mul_ps(dy2, dz0)) };
            let num_y = unsafe { slope_numerator(dx2, dz0, _mm_mul_ps(dz2, dx0)) };

            let inv_area = unsafe { rcp_nr2_ps(area, one) };
            let dz_dx = _mm_mul_ps(inv_area, num_x);
            let dz_dy = _mm_mul_ps(inv_area, num_y);

            let v0x = _mm_shuffle_ps::<0x00>(v0, v0);
            let v0y = _mm_shuffle_ps::<0x55>(v0, v0);
            let z_base = _mm_fmadd_ps(
                dz_dy,
                v0y,
                _mm_fmadd_ps(dz_dx, v0x, _mm_shuffle_ps::<0x00>(inv_z, inv_z)),
            );

            let edge_c = _mm_fnmadd_ps(ys, dx, _mm_mul_ps(dy, xs));

            let tri_c = _mm_insert_ps::<0x30>(edge_c, z_base);
            let neg_dz_dy = _mm_xor_ps(sign, _mm_shuffle_ps::<0x00>(dz_dy, dz_dy));
            let tri_a = _mm_blend_ps::<0x08>(dx, neg_dz_dy);
            let tri_b = _mm_insert_ps::<0x30>(dy, dz_dx);
            let tri_bbox = _mm_unpacklo_ps(floor_min, vmax);

            if is_tiny
                && (flags & 4 != 0)
                && !unsafe { has_pixel_coverage_avx2(tri_c, tri_a, tri_b, tri_bbox) }
            {
                break 'bin 0u32;
            }

            // 4x3 tile binning test (+0x4de9bf0..+0x4de9dc0)
            let area_ok = _mm_cmp_ps::<_CMP_LT_OS>(_mm_xor_ps(area, sign), area);

            let c32 = _mm_set1_ps(32.0);
            let c24 = _mm_set1_ps(24.0);
            let corner_x = _mm_and_ps(_mm_cmp_ps::<_CMP_LT_OS>(tri_b, zero), c32);
            let corner_y = _mm_and_ps(_mm_cmp_ps::<_CMP_NLT_US>(tri_a, zero), c24);
            let step_y24 = _mm_mul_ps(tri_a, c24);
            let base_e = _mm_fmsub_ps(tri_b, corner_x, _mm_mul_ps(tri_a, corner_y));

            let col_x_lo = _mm_set_ps(96.0, 64.0, 32.0, 0.0);
            let col_x_hi = _mm_set_ps(128.0, 96.0, 64.0, 32.0);

            let rhs_e0 = _mm_fnmadd_ps(
                col_x_lo,
                _mm_shuffle_ps::<0x00>(tri_b, tri_b),
                _mm_shuffle_ps::<0x00>(tri_c, tri_c),
            );
            let rhs_e1 = _mm_fnmadd_ps(
                col_x_lo,
                _mm_shuffle_ps::<0x55>(tri_b, tri_b),
                _mm_shuffle_ps::<0x55>(tri_c, tri_c),
            );
            let rhs_e2 = _mm_fnmadd_ps(
                col_x_lo,
                _mm_shuffle_ps::<0xaa>(tri_b, tri_b),
                _mm_shuffle_ps::<0xaa>(tri_c, tri_c),
            );

            let col_ok = _mm_and_ps(
                _mm_and_ps(
                    _mm_cmp_ps::<_CMP_LT_OS>(col_x_lo, _mm_shuffle_ps::<0x00>(vmax, vmax)),
                    _mm_cmp_ps::<_CMP_LT_OS>(_mm_shuffle_ps::<0x00>(floor_min, floor_min), col_x_hi),
                ),
                area_ok,
            );

            let min_y_s = _mm_movehdup_ps(floor_min);
            let max_y_s = _mm_movehdup_ps(vmax);

            // Row 0: y in [0, 24)
            let r0_s = _mm_and_ps(
                _mm_cmp_ps::<_CMP_LT_OS>(min_y_s, _mm_set_ss(24.0)),
                _mm_cmp_ps::<_CMP_LT_OS>(zero, max_y_s),
            );
            let r0_ok = _mm_shuffle_ps::<0x00>(r0_s, r0_s);
            let hit_r0 = _mm_and_ps(
                _mm_and_ps(
                    _mm_and_ps(
                        _mm_cmp_ps::<_CMP_LT_OS>(_mm_shuffle_ps::<0x00>(base_e, base_e), rhs_e0),
                        _mm_cmp_ps::<_CMP_LT_OS>(_mm_shuffle_ps::<0x55>(base_e, base_e), rhs_e1),
                    ),
                    _mm_and_ps(
                        _mm_cmp_ps::<_CMP_LT_OS>(_mm_shuffle_ps::<0xaa>(base_e, base_e), rhs_e2),
                        col_ok,
                    ),
                ),
                r0_ok,
            );

            // Row 1: y in [24, 48)
            let lhs1 = _mm_sub_ps(base_e, step_y24);
            let r1_s = _mm_and_ps(
                _mm_cmp_ps::<_CMP_LT_OS>(min_y_s, _mm_set_ss(48.0)),
                _mm_cmp_ps::<_CMP_LT_OS>(_mm_set_ss(24.0), max_y_s),
            );
            let r1_ok = _mm_shuffle_ps::<0x00>(r1_s, r1_s);
            let hit_r1 = _mm_and_ps(
                _mm_and_ps(
                    _mm_and_ps(
                        _mm_cmp_ps::<_CMP_LT_OS>(_mm_shuffle_ps::<0x00>(lhs1, lhs1), rhs_e0),
                        _mm_cmp_ps::<_CMP_LT_OS>(_mm_shuffle_ps::<0x55>(lhs1, lhs1), rhs_e1),
                    ),
                    _mm_and_ps(
                        _mm_cmp_ps::<_CMP_LT_OS>(_mm_shuffle_ps::<0xaa>(lhs1, lhs1), rhs_e2),
                        col_ok,
                    ),
                ),
                r1_ok,
            );

            // Row 2: y in [48, 72)
            let lhs2 = _mm_sub_ps(lhs1, step_y24);
            let r2_s = _mm_and_ps(
                _mm_cmp_ps::<_CMP_LT_OS>(min_y_s, _mm_set_ss(72.0)),
                _mm_cmp_ps::<_CMP_LT_OS>(_mm_set_ss(48.0), max_y_s),
            );
            let r2_ok = _mm_shuffle_ps::<0x00>(r2_s, r2_s);
            let hit_r2 = _mm_and_ps(
                _mm_and_ps(
                    _mm_and_ps(
                        _mm_cmp_ps::<_CMP_LT_OS>(_mm_shuffle_ps::<0x00>(lhs2, lhs2), rhs_e0),
                        _mm_cmp_ps::<_CMP_LT_OS>(_mm_shuffle_ps::<0x55>(lhs2, lhs2), rhs_e1),
                    ),
                    _mm_and_ps(
                        _mm_cmp_ps::<_CMP_LT_OS>(_mm_shuffle_ps::<0xaa>(lhs2, lhs2), rhs_e2),
                        col_ok,
                    ),
                ),
                r2_ok,
            );

            let k_tiles = (_mm_movemask_ps(hit_r0) as u32)
                | ((_mm_movemask_ps(hit_r1) as u32) << 4)
                | ((_mm_movemask_ps(hit_r2) as u32) << 8);
            if k_tiles == 0 {
                break 'bin 0u32;
            }

            // Write 64-byte triangle payload and scatter only to the hit tiles in `k_tiles`.
            // The sole rasterizer caller reads only `0..counts_large[t]` and `(counts_small[t]+1)..0x700`,
            // so skipping untouched tiles eliminates 9-11 dead writes + 16B->4B STLF stalls per triangle.
            let dst = unsafe { tri_out_base.offset((local_tri_idx as isize) << 6) };
            unsafe {
                _mm_storeu_ps(dst.cast(), tri_c);
                _mm_storeu_ps(dst.add(0x10).cast(), tri_a);
                _mm_storeu_ps(dst.add(0x20).cast(), tri_b);
                _mm_storeu_ps(dst.add(0x30).cast(), tri_bbox);
            }

            let tri_id = local_tri_idx.wrapping_add(base_tri_idx) as u16;
            let (counts_off, step): (usize, i32) = if is_small {
                (GRAPH_COUNTS_SMALL_OFF, -1)
            } else {
                (GRAPH_COUNTS_LARGE_OFF, 1)
            };
            let counts_ptr = unsafe { graph.add(counts_off) as *mut i32 };
            let tiles_hit = k_tiles.count_ones();
            let mut mask = k_tiles;
            while mask != 0 {
                let t = mask.trailing_zeros() as usize;
                mask &= mask - 1;
                unsafe {
                    let count_ptr = counts_ptr.add(t);
                    let slot = count_ptr.read();
                    count_ptr.write(slot.wrapping_add(step));
                    let list_base =
                        graph.add(GRAPH_TILE_LISTS_OFF + t * GRAPH_TILE_STRIDE) as *mut u16;
                    list_base.offset(slot as isize).write(tri_id);
                }
            }
            tiles_hit
        }
    }};
}

#[target_feature(enable = "avx2,fma")]
unsafe fn one_triangle(
    graph: *mut u8,
    v0_ptr: *const [f32; 4],
    v1_ptr: *const [f32; 4],
    v2_ptr: *const [f32; 4],
    tri_out_base: *mut u8,
    local_tri_idx: i32,
    base_tri_idx: i32,
) -> u64 {
    // SAFETY: the title's arguments.
    let (v0, v1, v2) = unsafe { (_mm_loadu_ps(v0_ptr.cast()), _mm_loadu_ps(v1_ptr.cast()), _mm_loadu_ps(v2_ptr.cast())) };
    let hit: u32 = setup_and_bin_triangle_avx2!(graph, v0, v1, v2, tri_out_base, local_tri_idx, base_tri_idx);
    u64::from(hit != 0)
}

#[target_feature(enable = "avx2,fma")]
unsafe fn large_triangles(
    tri_indices: *const u16,
    tri_count: i32,
    tri_data: *const u8,
    depth_tile: *mut f32,
    tile_origin: *const [f32; 4],
) {
    if tri_count <= 0 {
        return;
    }
    let orig = unsafe { _mm_loadu_ps(tile_origin.cast()) };
    let tile_x = _mm_shuffle_ps::<0x00>(orig, orig);
    let tile_y = _mm_shuffle_ps::<0x55>(orig, orig);

    let sub_x_base = _mm_add_ps(tile_x, _mm_set_ps(0.5, 0.0, 0.5, 0.0));
    let sub_y_neg = _mm_sub_ps(_mm_set_ps(-0.5, -0.5, -0.0, -0.0), tile_y);

    let sub_x_lo = _mm_add_ps(tile_x, _mm_set_ps(24.0, 16.0, 8.0, 0.0));
    let sub_x_hi = _mm_add_ps(tile_x, _mm_set_ps(32.0, 24.0, 16.0, 8.0));
    let sub_y_lo = _mm_add_ps(tile_y, _mm_set_ps(18.0, 12.0, 6.0, 0.0));
    let sub_y_hi = _mm_add_ps(tile_y, _mm_set_ps(24.0, 18.0, 12.0, 6.0));

    let sign = _mm_set1_ps(-0.0);
    let eight = _mm_set1_ps(8.0);
    let six = _mm_set1_ps(6.0);
    let col_offs256 = _mm256_set_ps(24.0, 16.0, 8.0, 0.0, 24.0, 16.0, 8.0, 0.0);
    let r01_mul = _mm256_set_ps(-1.0, -1.0, -1.0, -1.0, -0.0, -0.0, -0.0, -0.0);
    let r23_mul = _mm256_set_ps(-3.0, -3.0, -3.0, -3.0, -2.0, -2.0, -2.0, -2.0);
    let q01_mul = _mm256_set_ps(1.0, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0);
    let q23_mul = _mm256_set_ps(3.0, 3.0, 3.0, 3.0, 2.0, 2.0, 2.0, 2.0);
    let q45_mul = _mm256_set_ps(5.0, 5.0, 5.0, 5.0, 4.0, 4.0, 4.0, 4.0);
    let q67_mul = _mm256_set_ps(7.0, 7.0, 7.0, 7.0, 6.0, 6.0, 6.0, 6.0);

    for i in 0..(tri_count as usize) {
        let tri_idx = unsafe { tri_indices.add(i).read() as usize };
        let tp = unsafe { tri_data.add(tri_idx << 6) };

        let c = unsafe { _mm_loadu_ps(tp.cast()) };
        let a = unsafe { _mm_loadu_ps(tp.add(0x10).cast()) };
        let b = unsafe { _mm_loadu_ps(tp.add(0x20).cast()) };
        let bbox = unsafe { _mm_loadu_ps(tp.add(0x30).cast()) };

        // (Not theirs: the title writes places a triangle does not touch as well, which takes a number that is none, of a triangle before, out of
        // them. Such triangles, and those behind them, are left to the title's own code.)
        let none = _mm_setzero_ps();
        let odd = _mm_fmadd_ps(a, none, _mm_fmadd_ps(b, none, _mm_mul_ps(c, none)));
        if _mm_movemask_ps(_mm_cmp_ps::<_CMP_UNORD_Q>(odd, odd)) != 0 {
            unsafe {
                let was: Large = std::mem::transmute(LARGE_AS_WAS.load(Ordering::Relaxed));
                return was(tri_indices.add(i), tri_count - i as i32, tri_data, depth_tile, tile_origin);
            }
        }

        let min_x = _mm_shuffle_ps::<0x00>(bbox, bbox);
        let max_x = _mm_shuffle_ps::<0x55>(bbox, bbox);
        let min_y = _mm_shuffle_ps::<0xaa>(bbox, bbox);
        let max_y = _mm_shuffle_ps::<0xff>(bbox, bbox);

        let col_ok4 = (_mm_movemask_ps(_mm_and_ps(
            _mm_cmp_ps::<_CMP_LT_OS>(min_x, sub_x_hi),
            _mm_cmp_ps::<_CMP_LT_OS>(sub_x_lo, max_x),
        )) & 0x0f) as u16;
        let row_ok4 = _mm_movemask_ps(_mm_and_ps(
            _mm_cmp_ps::<_CMP_LT_OS>(min_y, sub_y_hi),
            _mm_cmp_ps::<_CMP_LT_OS>(sub_y_lo, max_y),
        )) & 0x0f;
        // Spread the row bits into nibble positions and intersect the
        // resulting 4x4 mask with the repeated column mask.
        let rows = (row_ok4 | (row_ok4 << 6)) & 0x0303;
        let rows = ((rows | (rows << 3)) & 0x1111) as u16;
        let bbox_mask16 = col_ok4.wrapping_mul(0x1111) & (rows * 15);
        if bbox_mask16 == 0 {
            continue;
        }

        let neg_b = _mm_xor_ps(sign, b);
        let neg_a = _mm_xor_ps(sign, a);
        let corner_x = _mm_and_ps(_mm_cmp_ps::<_CMP_LT_OS>(b, neg_b), eight);
        let corner_y = _mm_and_ps(_mm_cmp_ps::<_CMP_NLT_US>(a, neg_a), six);

        let mut corner_e = _mm_mul_ps(b, tile_x);
        corner_e = _mm_fnmadd_ps(a, tile_y, corner_e);
        corner_e = _mm_fnmadd_ps(a, corner_y, corner_e);
        corner_e = _mm_fmadd_ps(b, corner_x, corner_e);

        let step6a = _mm_mul_ps(six, a);
        let step6a256 = _mm256_set_m128(step6a, step6a);
        let ce256 = _mm256_set_m128(corner_e, corner_e);
        let rows01 = _mm256_fmadd_ps(step6a256, r01_mul, ce256);
        let rows23 = _mm256_fmadd_ps(step6a256, r23_mul, ce256);

        let rhs0 = _mm256_fmadd_ps(
            col_offs256,
            _mm256_broadcastss_ps(neg_b),
            _mm256_broadcastss_ps(c),
        );
        let rhs1 = _mm256_fmadd_ps(
            col_offs256,
            _mm256_broadcastss_ps(_mm_shuffle_ps::<0x55>(neg_b, neg_b)),
            _mm256_broadcastss_ps(_mm_shuffle_ps::<0x55>(c, c)),
        );
        let rhs2 = _mm256_fmadd_ps(
            col_offs256,
            _mm256_broadcastss_ps(_mm_shuffle_ps::<0xaa>(neg_b, neg_b)),
            _mm256_broadcastss_ps(_mm_shuffle_ps::<0xaa>(c, c)),
        );

        let hit01 = _mm256_movemask_ps(_mm256_and_ps(
            _mm256_and_ps(
                _mm256_cmp_ps::<_CMP_LT_OS>(_mm256_shuffle_ps::<0x00>(rows01, rows01), rhs0),
                _mm256_cmp_ps::<_CMP_LT_OS>(_mm256_shuffle_ps::<0x55>(rows01, rows01), rhs1),
            ),
            _mm256_cmp_ps::<_CMP_LT_OS>(_mm256_shuffle_ps::<0xaa>(rows01, rows01), rhs2),
        )) as u16;
        let hit23 = _mm256_movemask_ps(_mm256_and_ps(
            _mm256_and_ps(
                _mm256_cmp_ps::<_CMP_LT_OS>(_mm256_shuffle_ps::<0x00>(rows23, rows23), rhs0),
                _mm256_cmp_ps::<_CMP_LT_OS>(_mm256_shuffle_ps::<0x55>(rows23, rows23), rhs1),
            ),
            _mm256_cmp_ps::<_CMP_LT_OS>(_mm256_shuffle_ps::<0xaa>(rows23, rows23), rhs2),
        )) as u16;

        let mut active_mask = (hit01 | (hit23 << 8)) & bbox_mask16;
        if active_mask == 0 {
            continue;
        }

        // Compute row-0 subpixel quad offsets and per-row increments once per triangle.
        let r0_e0 = _mm_fmadd_ps(
            sub_y_neg,
            _mm_shuffle_ps::<0x00>(a, a),
            _mm_mul_ps(sub_x_base, _mm_shuffle_ps::<0x00>(b, b)),
        );
        let r0_e1 = _mm_fmadd_ps(
            sub_y_neg,
            _mm_shuffle_ps::<0x55>(a, a),
            _mm_mul_ps(sub_x_base, _mm_shuffle_ps::<0x55>(b, b)),
        );
        let r0_e2 = _mm_fmadd_ps(
            sub_y_neg,
            _mm_shuffle_ps::<0xaa>(a, a),
            _mm_mul_ps(sub_x_base, _mm_shuffle_ps::<0xaa>(b, b)),
        );
        let r0_zz = _mm_fmadd_ps(
            sub_y_neg,
            _mm_shuffle_ps::<0xff>(a, a),
            _mm_mul_ps(sub_x_base, _mm_shuffle_ps::<0xff>(b, b)),
        );

        let da0 = _mm_shuffle_ps::<0x00>(neg_a, neg_a);
        let da1 = _mm_shuffle_ps::<0x55>(neg_a, neg_a);
        let da2 = _mm_shuffle_ps::<0xaa>(neg_a, neg_a);
        let da3 = _mm_shuffle_ps::<0xff>(neg_a, neg_a);

        // These offsets are shared by every pair of quads in every
        // active subtile. Keep the original successive rounding per row.
        let zero = _mm256_setzero_ps();
        let mut offsets = [(zero, zero, zero, zero); 6];
        let mut e0 = r0_e0;
        let mut e1 = r0_e1;
        let mut e2 = r0_e2;
        let mut zz = r0_zz;
        for (row, offset) in offsets.iter_mut().enumerate() {
            *offset = (
                _mm256_set_m128(e0, e0),
                _mm256_set_m128(e1, e1),
                _mm256_set_m128(e2, e2),
                _mm256_set_m128(zz, zz),
            );
            if row < 5 {
                e0 = _mm_add_ps(e0, da0);
                e1 = _mm_add_ps(e1, da1);
                e2 = _mm_add_ps(e2, da2);
                zz = _mm_add_ps(zz, da3);
            }
        }
        let neg_b256 = _mm256_set_m128(neg_b, neg_b);

        while active_mask != 0 {
            let sub = active_mask.trailing_zeros() as usize;
            active_mask &= active_mask - 1;
            let sx = sub & 3;
            let sy = sub >> 2;

            let sub_ox = _mm_set1_ps((sx * 8) as f32);
            let sub_oy = _mm_set1_ps((sy * 6) as f32);
            let sub_base_128 = _mm_fnmadd_ps(sub_ox, b, _mm_fmadd_ps(a, sub_oy, c));
            let sub_base = _mm256_set_m128(sub_base_128, sub_base_128);

            let sub_ptr = unsafe { depth_tile.add(sy * 768 + sx * 32) };
            // Finish a pair of quads before creating the next pair's
            // edge vectors so their live ranges do not overlap.
            for (chunk, mult) in [q01_mul, q23_mul, q45_mul, q67_mul].into_iter().enumerate() {
                let q = _mm256_fmadd_ps(neg_b256, mult, sub_base);
                let e0 = _mm256_shuffle_ps::<0>(q, q);
                let e1 = _mm256_shuffle_ps::<0x55>(q, q);
                let e2 = _mm256_shuffle_ps::<0xaa>(q, q);
                let zz = _mm256_shuffle_ps::<0xff>(q, q);
                for (row, &(t0, t1, t2, tz)) in offsets.iter().enumerate() {
                    let m = _mm256_and_ps(
                        _mm256_and_ps(
                            _mm256_cmp_ps::<_CMP_LT_OS>(t0, e0),
                            _mm256_cmp_ps::<_CMP_LT_OS>(t1, e1),
                        ),
                        _mm256_cmp_ps::<_CMP_LT_OS>(t2, e2),
                    );
                    if _mm256_testz_ps(m, m) == 0 {
                        let d = _mm256_and_ps(m, _mm256_sub_ps(zz, tz));
                        let p = unsafe { sub_ptr.add(row * 128 + chunk * 8) };
                        let old = unsafe { _mm256_loadu_ps(p) };
                        unsafe { _mm256_storeu_ps(p, _mm256_max_ps(old, d)) };
                    }
                }
            }
        }
    }
}

#[inline]
#[target_feature(enable = "avx2,fma")]
fn camera_lanes<const IMM: i32>(row: __m128) -> __m256 {
    let pairs = _mm256_zextps128_ps256(_mm_shuffle_ps::<IMM>(row, row));
    _mm256_castpd_ps(_mm256_permute4x64_pd::<0x50>(_mm256_castps_pd(pairs)))
}

#[inline]
#[target_feature(enable = "avx2,fma")]
fn all_lanes(mask: __m128) -> bool {
    _mm_movemask_ps(mask) == 0xf
}

#[inline]
#[target_feature(enable = "avx2,fma")]
fn not_above(a: __m128, b: __m128) -> bool {
    let zero = _mm_setzero_ps();
    all_lanes(_mm_and_ps(_mm_cmple_ps(a, zero), _mm_cmple_ps(b, zero)))
}

#[inline]
#[target_feature(enable = "avx2,fma")]
fn reciprocal(v: __m128) -> __m128 {
    let guess = _mm_rcp_ps(v);
    _mm_fnmadd_ps(_mm_fmsub_ps(guess, v, splat_bits(ONE_BITS)), guess, guess)
}

#[inline]
#[target_feature(enable = "avx2,fma")]
fn screen_bounds(nx: __m128, ny: __m128, fx: __m128, fy: __m128, nw: __m128, fw: __m128, zmin: __m128, zmax: __m128) -> (__m128, __m128) {
    let near = reciprocal(nw);
    let far = reciprocal(fw);
    let (sxn, syn) = (_mm_mul_ps(near, nx), _mm_mul_ps(near, ny));
    let (syf, sxf) = (_mm_mul_ps(far, fy), _mm_mul_ps(far, fx));
    let (lx, ly) = (_mm_min_ps(sxn, sxf), _mm_min_ps(syn, syf));
    let (hx, hy) = (_mm_max_ps(sxn, sxf), _mm_max_ps(syn, syf));
    let a = _mm_unpacklo_ps(lx, zmin);
    let b = _mm_unpacklo_ps(ly, zmin);
    let c = _mm_unpackhi_ps(lx, zmin);
    let d = _mm_unpackhi_ps(ly, zmin);
    let low = _mm_min_ps(
        _mm_min_ps(_mm_unpacklo_ps(a, b), _mm_unpackhi_ps(a, b)),
        _mm_min_ps(_mm_unpacklo_ps(c, d), _mm_unpackhi_ps(c, d)),
    );
    let e = _mm_unpacklo_ps(hx, zmax);
    let f = _mm_unpackhi_ps(hx, zmax);
    let g = _mm_unpacklo_ps(hy, zmax);
    let h = _mm_unpackhi_ps(hy, zmax);
    let high = _mm_max_ps(
        _mm_max_ps(_mm_unpacklo_ps(e, g), _mm_unpackhi_ps(e, g)),
        _mm_max_ps(_mm_unpacklo_ps(f, h), _mm_unpackhi_ps(f, h)),
    );
    (low, high)
}

#[inline]
#[target_feature(enable = "avx2,fma")]
fn depth_bounds(zmin: __m128, zmax: __m128) -> (__m128, __m128) {
    let low = _mm_min_ps(_mm_min_ps(lane::<0>(zmin), lane::<1>(zmin)), _mm_min_ps(lane::<2>(zmin), lane::<3>(zmin)));
    let high = _mm_max_ps(_mm_max_ps(lane::<0>(zmax), lane::<1>(zmax)), _mm_max_ps(lane::<2>(zmax), lane::<3>(zmax)));
    let edges = _mm_setr_ps(HIZ_TILES_WIDE, HIZ_TILES_HIGH, 0.0, HIZ_TILES_WIDE);
    (_mm_blend_ps::<4>(_mm_setzero_ps(), low), _mm_blend_ps::<0xb>(high, edges))
}

#[target_feature(enable = "avx2,fma")]
unsafe fn behind(lo: usize, hi: usize) -> u8 {
    unsafe {
        let image = super::small_cuts::at(0);
        let a = ld(lo, 0);
        let b = ld(hi, 0);
        let rows = [ld(image, HIZ_CAMERA), ld(image, HIZ_CAMERA + 0x10), ld(image, HIZ_CAMERA + 0x20), ld(image, HIZ_CAMERA + 0x30)];
        let ys = _mm_shuffle_ps::<0x55>(a, b);
        let y = _mm256_set_m128(ys, ys);
        let xs = _mm_permute_ps::<0xd8>(_mm_shuffle_ps::<0x00>(a, b));
        let x = _mm256_set_m128(xs, xs);
        let za = _mm256_set1_ps(rd(lo, 8));
        let zb = _mm256_set1_ps(rd(hi, 8));
        let [c0, c1, c2, c3] = [camera_lanes::<0x50>(rows[0]), camera_lanes::<0x50>(rows[1]), camera_lanes::<0x50>(rows[2]), camera_lanes::<0x50>(rows[3])];
        let near = _mm256_fmadd_ps(c2, za, c3);
        let far = _mm256_fmadd_ps(zb, c2, c3);
        let near = _mm256_fmadd_ps(c1, y, near);
        let far = _mm256_fmadd_ps(y, c1, far);
        let near = _mm256_fmadd_ps(c0, x, near);
        let far = _mm256_fmadd_ps(x, c0, far);
        let (nx, ny) = (_mm256_castps256_ps128(near), _mm256_extractf128_ps::<1>(near));
        let (fx, fy) = (_mm256_castps256_ps128(far), _mm256_extractf128_ps::<1>(far));
        if not_above(nx, fx) || not_above(ny, fy) {
            return 1;
        }
        let [d0, d1, d2, d3] = [camera_lanes::<0xfa>(rows[0]), camera_lanes::<0xfa>(rows[1]), camera_lanes::<0xfa>(rows[2]), camera_lanes::<0xfa>(rows[3])];
        let near = _mm256_fmadd_ps(d2, za, d3);
        let far = _mm256_fmadd_ps(d2, zb, d3);
        let near = _mm256_fmadd_ps(d1, y, near);
        let far = _mm256_fmadd_ps(d1, y, far);
        let far = _mm256_fmadd_ps(d0, x, far);
        let near = _mm256_fmadd_ps(d0, x, near);
        let (nz, nw) = (_mm256_castps256_ps128(near), _mm256_extractf128_ps::<1>(near));
        let (fz, fw) = (_mm256_castps256_ps128(far), _mm256_extractf128_ps::<1>(far));
        if not_above(nz, fz) {
            return 1;
        }
        let tall = _mm_set1_ps(HIZ_TILES_HIGH);
        if all_lanes(_mm_and_ps(_mm_cmplt_ps(_mm_mul_ps(nw, tall), ny), _mm_cmplt_ps(_mm_mul_ps(tall, fw), fy))) {
            return 1;
        }
        let wide = _mm_set1_ps(HIZ_TILES_WIDE);
        if all_lanes(_mm_and_ps(_mm_cmplt_ps(_mm_mul_ps(nw, wide), nx), _mm_cmplt_ps(_mm_mul_ps(fw, wide), fx))) {
            return 1;
        }
        let scale = splat_at(image, HIZ_DEPTH_SCALE);
        let zn = _mm_mul_ps(scale, nz);
        let zf = _mm_mul_ps(scale, fz);
        let zmin = _mm_min_ps(zn, zf);
        let zmax = _mm_max_ps(zn, zf);
        let ahead = all_lanes(_mm_cmplt_ps(_mm_xor_ps(nw, splat_bits(SIGN_BIT)), nw)) && all_lanes(_mm_cmplt_ps(_mm_setzero_ps(), fw));
        let (low, high) = if ahead {
            screen_bounds(nx, ny, fx, fy, nw, fw, zmin, zmax)
        } else {
            depth_bounds(zmin, zmax)
        };
        let half = splat_bits(HALF_BITS);
        let zero = _mm_setzero_ps();
        let start = _mm_round_ps::<0x03>(_mm_mul_ps(low, half));
        let span = _mm_unpacklo_ps(_mm_add_ps(start, start), _mm_round_ps::<0x02>(high));
        let span = _mm_min_ps(_mm_max_ps(span, zero), _mm_setr_ps(HIZ_TILES_WIDE, HIZ_TILES_WIDE, HIZ_TILES_HIGH, HIZ_TILES_HIGH));
        let tiles = _mm_cvttps_epi32(span);
        let row0 = _mm_extract_epi32::<2>(tiles);
        let row_count = _mm_extract_epi32::<3>(tiles).wrapping_sub(row0);
        if row_count <= 0 {
            return 1;
        }
        let col0 = _mm_cvtsi128_si32(tiles);
        let col_count = _mm_extract_epi32::<1>(tiles).wrapping_sub(col0);
        if col_count <= 0 {
            return 1;
        }
        let inv_depth = reciprocal(_mm_max_ps(lane::<2>(low), splat_bits(MIN_NORMAL_BITS)));
        let clamp = _mm_setr_ps(HIZ_TILES_WIDE, HIZ_TILES_HIGH, HIZ_TILES_HIGH, HIZ_TILES_HIGH);
        let two = _mm_set1_ps(2.0);
        let quarter = _mm_set1_ps(-0.25);
        let l = _mm_round_ps::<0x03>(_mm_fmadd_ps(_mm_min_ps(_mm_max_ps(low, zero), clamp), two, quarter));
        let h = _mm_round_ps::<0x02>(_mm_fmsub_ps(_mm_min_ps(_mm_max_ps(high, zero), clamp), two, quarter));
        let (l, h) = (_mm_mul_ps(l, half), _mm_mul_ps(h, half));
        let center = _mm_mul_ps(_mm_add_ps(h, l), half);
        let extent = _mm_mul_ps(_mm_sub_ps(h, l), half);
        let dx = _mm_sub_ps(_mm_add_ps(lane::<0>(span), _mm_setr_ps(0.0, 0.5, 0.0, 0.5)), lane::<0>(center));
        let dx_start = _mm256_set_m128(_mm_add_ps(dx, splat_bits(ONE_BITS)), dx);
        let dy = _mm_sub_ps(_mm_add_ps(lane::<2>(span), _mm_setr_ps(0.0, 0.0, 0.5, 0.5)), lane::<1>(center));
        let mut dy = _mm256_set_m128(dy, dy);
        let reach_x = _mm256_broadcastss_ps(extent);
        let reach_y = _mm256_broadcastss_ps(lane::<1>(extent));
        let inv_depth = _mm256_set_m128(inv_depth, inv_depth);
        let abs = _mm256_castsi256_ps(_mm256_set1_epi32(ABS_BITS as i32));
        let one = _mm256_set1_ps(1.0);
        let step = _mm256_set1_ps(2.0);
        let tiles_base: usize = rd(rd::<usize>(image, HIZ_VIEWS), 0x1d50);
        let mut row = tiles_base
            .wrapping_add((col0 as isize as usize) << 4)
            .wrapping_add(((row0 << 6) as isize as usize) << 4);
        let mut done = 0;
        loop {
            let upper = _mm256_cmp_ps::<_CMP_LE_OS>(_mm256_and_ps(dy, abs), reach_y);
            let lower = _mm256_cmp_ps::<_CMP_LE_OS>(_mm256_and_ps(_mm256_add_ps(dy, one), abs), reach_y);
            let reach_upper = _mm256_and_ps(upper, reach_x);
            let reach_lower = _mm256_and_ps(lower, reach_x);
            let mut dx = dx_start;
            let mut at = row;
            let mut col = 0;
            loop {
                let far_row = _mm256_loadu_ps(at.wrapping_add(0x400) as *const f32);
                let near_row = _mm256_loadu_ps(at as *const f32);
                let ax = _mm256_and_ps(dx, abs);
                let hit_upper = _mm256_and_ps(
                    _mm256_cmp_ps::<_CMP_LE_OS>(ax, reach_upper),
                    _mm256_and_ps(_mm256_cmp_ps::<_CMP_LT_OS>(near_row, inv_depth), upper),
                );
                let hit_lower = _mm256_and_ps(_mm256_cmp_ps::<_CMP_LT_OS>(far_row, inv_depth), _mm256_cmp_ps::<_CMP_LE_OS>(ax, reach_lower));
                let hit = _mm256_or_ps(hit_upper, hit_lower);
                if _mm256_testz_ps(hit, hit) == 0 {
                    return 0;
                }
                dx = _mm256_add_ps(dx, step);
                at = at.wrapping_add(0x20);
                col += 2;
                if col >= col_count {
                    break;
                }
            }
            dy = _mm256_add_ps(step, dy);
            row = row.wrapping_add(0x800);
            done += 2;
            if done >= row_count {
                return 1;
            }
        }
    }
}

#[inline(always)]
fn block_load_may_leave_array_page(pairs: usize, remaining: u32) -> bool {
    remaining < SHADER_PARAM_LANES && pairs % PAGE_BYTES > PAGE_BYTES - SHADER_PARAM_BLOCK_BYTES
}

#[inline]
#[target_feature(enable = "avx2,bmi2")]
unsafe fn shader_param_matches(
    block: *const u8,
    key_bits: std::arch::x86_64::__m256i,
    needle: std::arch::x86_64::__m256i,
) -> u32 {
    use std::arch::x86_64::{
        _mm256_and_si256, _mm256_castps_si256, _mm256_castsi256_ps, _mm256_cmpeq_epi32,
        _mm256_loadu_ps, _mm256_movemask_ps, _mm256_permute4x64_epi64, _mm256_shuffle_ps,
    };

    unsafe {
        let low = _mm256_loadu_ps(block.cast());
        let high = _mm256_loadu_ps(block.add(SHADER_PARAM_BLOCK_BYTES / 2).cast());
        let keys = _mm256_castps_si256(_mm256_shuffle_ps::<0x88>(low, high));
        let keys = _mm256_and_si256(_mm256_permute4x64_epi64::<0xd8>(keys), key_bits);
        _mm256_movemask_ps(_mm256_castsi256_ps(_mm256_cmpeq_epi32(keys, needle))) as u32
    }
}

#[target_feature(enable = "avx2,bmi2")]
unsafe fn shader_parameter(
    array: *const *const *const u8,
    count: u16,
    key: u32,
) -> u8 {
    use std::arch::x86_64::{_bzhi_u32, _mm256_set1_epi32};

    unsafe {
        let key_bits = _mm256_set1_epi32(!3);
        let needle = _mm256_set1_epi32((key << 2) as i32);
        for i in 0..usize::from(count) {
            let table = array.add(i).read().read().add(0xc98).cast::<*const u8>().read().add(8);
            let mut remaining = u32::from(table.add(3).read());
            if remaining == 0 {
                continue;
            }
            let mut pairs = table.add(usize::from(table.add(0x0e).cast::<u16>().read_unaligned()));
            loop {
                let matches = if block_load_may_leave_array_page(pairs as usize, remaining) {
                    let before = SHADER_PARAM_LANES - remaining;
                    let block = pairs.sub(before as usize * SHADER_PARAM_PAIR_BYTES);
                    shader_param_matches(block, key_bits, needle) >> before
                } else {
                    _bzhi_u32(shader_param_matches(pairs, key_bits, needle), remaining)
                };
                if matches != 0 {
                    let pair = pairs.add(matches.trailing_zeros() as usize * SHADER_PARAM_PAIR_BYTES);
                    if pair.read() & 3 == 0 && pair.add(4).cast::<u32>().read_unaligned() != u32::MAX {
                        return 1;
                    }
                    break;
                }
                if remaining <= SHADER_PARAM_LANES {
                    break;
                }
                remaining -= SHADER_PARAM_LANES;
                pairs = pairs.add(SHADER_PARAM_BLOCK_BYTES);
            }
        }
    }
    0
}

#[target_feature(enable = "avx2,fma,bmi1,bmi2")]
unsafe fn component(list: usize, key: u32) -> usize {
    unsafe {
        if key > 0x3d || rd::<u32>(list, 8 + (key as usize >> 5) * 4) >> (key & 31) & 1 == 0 {
            return 0;
        }
        let mut node: usize = rd(list, 0);
        while node != 0 {
            let item: usize = rd(node, 0);
            let vtable: usize = rd(item, 0);
            let identify: IdentifyFn = std::mem::transmute(rd::<usize>(vtable, 8));
            if identify(item) == key {
                return item;
            }
            node = rd(node, 8);
        }
        0
    }
}
