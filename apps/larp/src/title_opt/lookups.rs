//! Three small functions the title calls very often (`LARP_TITLE_CUTS`, a bit
//! each). The idea to replace these three is from ravana 523f11e79, by way of
//! vodka-rdna 01933835; written anew here and held against the title's code.
//!
//! - `47dc0`, a key's place in an open table: some half of its time is the
//!   wait for the table's line, the rest a comparison made in several steps.
//! - `54c03e0`, spheres near a point, eight at once: the title packs and
//!   stores all eight also where none of them is near.
//! - `55ae100`, empties a table of chains: sixteen chains looked at at once.

use std::arch::x86_64::*;

pub(super) type Place = unsafe extern "win64" fn(*const u8, u32, *mut u32) -> u32;
pub(super) type Near = unsafe extern "win64" fn(*mut u32, *mut f32, u32, *const u8, u32, u32, *const [f32; 3]) -> u32;
pub(super) type Empty = unsafe extern "win64" fn(*mut u8) -> *mut u8;

/// Whether `key` is there, and its place.
pub(super) unsafe extern "win64" fn place(of: *const u8, key: u32, to: *mut u32) -> u32 {
    // SAFETY: the title's arguments, read as its own code reads them.
    unsafe {
        if of.add(0x1c).cast::<u32>().read() == 0 {
            // No table: the first keys are their own places.
            let first = u32::from(of.add(0x6c).cast::<u16>().read());
            let place = if key < first {
                key
            } else if first == 1 && of.add(0x28).cast::<*const u8>().read().add(0x1c).cast::<u32>().read() == key {
                0
            } else {
                return 0;
            };
            to.write(place);
            return 1;
        }
        let size = of.add(0x18).cast::<u32>().read();
        if key == u32::MAX || size == 0 {
            return 0;
        }
        let pairs = of.add(0x20).cast::<*const [u32; 2]>().read();
        let mut at = key & (size - 1);
        loop {
            let pair = pairs.add(at as usize).cast::<u32>();
            let held = pair.read();
            if held == key {
                to.write(pair.add(1).read());
                return 1;
            }
            if held == u32::MAX {
                return 0;
            }
            at = (at + 1) & (size - 1);
        }
    }
}

/// For each set of lanes: these first, in order.
static PACKED: [[u8; 8]; 256] = {
    let mut rows = [[0u8; 8]; 256];
    let mut set = 0;
    while set < 256 {
        let (mut lane, mut n) = (0, 0);
        while lane < 8 {
            if set >> lane & 1 == 1 {
                rows[set][n] = lane as u8;
                n += 1;
            }
            lane += 1;
        }
        set += 1;
    }
    rows
};

/// Numbers and squared distances of the spheres `point` is in, put behind the
/// `count` there; how many then. (Behind the last, up to eight more are
/// written over, as by the title, with other leavings.)
pub(super) unsafe extern "win64" fn near(
    numbers: *mut u32,
    distances: *mut f32,
    count: u32,
    spheres: *const u8,
    first: u32,
    end: u32,
    point: *const [f32; 3],
) -> u32 {
    if first >= end {
        return count;
    }
    // SAFETY: the title's arguments; the site is only taken with AVX2 and FMA.
    unsafe { near_wide(numbers, distances, count, spheres, first, end, point) }
}

#[target_feature(enable = "avx2,fma,popcnt")]
unsafe fn near_wide(
    numbers: *mut u32,
    distances: *mut f32,
    mut count: u32,
    spheres: *const u8,
    first: u32,
    end: u32,
    point: *const [f32; 3],
) -> u32 {
    // SAFETY: the caller's.
    unsafe {
        let array = |at: usize| spheres.add(at).cast::<*const f32>().read();
        let (xs, ys, zs, radii) = (array(0x08), array(0x10), array(0x18), array(0x20));
        let there = _mm256_set1_epi32(spheres.cast::<i32>().read());
        let [x, y, z] = *point;
        let (x, y, z) = (_mm256_set1_ps(x), _mm256_set1_ps(y), _mm256_set1_ps(z));
        let mut lanes = _mm256_or_si256(
            _mm256_set1_epi32(first.wrapping_mul(8) as i32),
            _mm256_setr_epi32(0, 1, 2, 3, 4, 5, 6, 7),
        );
        for block in first as usize..end as usize {
            let at = 8 * block;
            let dx = _mm256_sub_ps(_mm256_loadu_ps(xs.add(at)), x);
            let dy = _mm256_sub_ps(_mm256_loadu_ps(ys.add(at)), y);
            let dz = _mm256_sub_ps(_mm256_loadu_ps(zs.add(at)), z);
            let far = _mm256_fmadd_ps(dz, dz, _mm256_fmadd_ps(dy, dy, _mm256_mul_ps(dx, dx)));
            let inside = _mm256_cmp_ps::<_CMP_LE_OS>(far, _mm256_loadu_ps(radii.add(at)));
            let set = _mm256_movemask_ps(_mm256_and_ps(inside, _mm256_castsi256_ps(_mm256_cmpgt_epi32(there, lanes)))) as u32;
            if set != 0 {
                let order = _mm256_cvtepu8_epi32(_mm_loadl_epi64(PACKED[set as usize & 0xff].as_ptr().cast()));
                _mm256_storeu_si256(numbers.add(count as usize).cast(), _mm256_permutevar8x32_epi32(lanes, order));
                _mm256_storeu_ps(distances.add(count as usize), _mm256_permutevar8x32_ps(far, order));
                count = count.wrapping_add(set.count_ones());
            }
            lanes = _mm256_add_epi32(lanes, _mm256_set1_epi32(8));
        }
        count
    }
}

/// Puts all chains of the table back with the free ones; the table.
pub(super) unsafe extern "win64" fn empty(owner: *mut u8) -> *mut u8 {
    // SAFETY: the title's argument; the site is only taken with AVX2.
    unsafe {
        let table = owner.add(0xf0010).cast::<*mut u8>().read();
        let chains = table.add(8).cast::<u32>().read() as usize;
        let left = table.add(0x10).cast::<u32>().read();
        if chains != 0 && left != 0 {
            free_chains(table, chains, left);
        }
        table.add(0x10).cast::<u32>().write(0);
        owner.add(0xf001c).cast::<u32>().write(0x3000);
        table
    }
}

#[target_feature(enable = "avx2")]
unsafe fn free_chains(table: *mut u8, chains: usize, mut left: u32) {
    // SAFETY: the caller's.
    unsafe {
        let heads = table.cast::<*mut *mut u8>().read();
        let mut free = table.add(0x28).cast::<*mut u8>().read();
        let mut at = 0;
        // (The title stops behind the chain with the last one in use.)
        while left != 0 && at < chains {
            let n = (chains - at).min(16);
            let mut used = if n == 16 {
                let four = |i: usize| {
                    let v = _mm256_loadu_si256(heads.add(at + 4 * i).cast());
                    _mm256_movemask_pd(_mm256_castsi256_pd(_mm256_cmpeq_epi64(v, _mm256_setzero_si256()))) as u32
                };
                !(four(0) | four(1) << 4 | four(2) << 8 | four(3) << 12) & 0xffff
            } else {
                (0..n).fold(0, |set, i| set | u32::from(!heads.add(at + i).read().is_null()) << i)
            };
            while used != 0 && left != 0 {
                let head = heads.add(at + used.trailing_zeros() as usize);
                used &= used - 1;
                let mut node = head.read();
                while !node.is_null() {
                    let next = node.add(0x20).cast::<*mut u8>().read();
                    node.cast::<*mut u8>().write(free);
                    free = node;
                    left = left.wrapping_sub(1);
                    node = next;
                }
                head.write(std::ptr::null_mut());
            }
            at += n;
        }
        table.add(0x28).cast::<*mut u8>().write(free);
    }
}
