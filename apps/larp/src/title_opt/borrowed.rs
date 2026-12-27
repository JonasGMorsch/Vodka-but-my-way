//! `1d7580`, whether one of a set of shaders has a parameter, as larp-more-better 0.9.1 has rewritten it (`crates/larp-recomp/src/lookup.rs`;
//! GPL-3.0-or-later, as this is): eight keys at a time.
//!
//! Held against the title's own code with 20,000 calls the game made on a drive (12/27, Haswell Xeon at 2.30 GHz): 314 -> 177 ns, the same answers.
//! By the same measure four more of theirs were NOT quicker and are not here: `5283bf0` large triangles +1 %, `4e3c0e0` a box behind the picture +3 %,
//! `4de98b0` one triangle +7 %, `4e8f440` a part by its number +7 %. (With made-up calls all four had looked 17 to 38 % quicker.) They, and what writes
//! calls down and replays them, are in commit 1b9220e0.
//!
//! `LARP_TITLE_BORROWED=0` (live, for tests): the title's own code.

use hustler_pc::render::live::Live;
use std::sync::atomic::{AtomicUsize, Ordering};

static WANTED: Live = Live::new("LARP_TITLE_BORROWED");

pub(super) static PARAMETER_AS_WAS: AtomicUsize = AtomicUsize::new(0);

pub(super) type Parameter = unsafe extern "win64" fn(*const *const *const u8, u16, u32) -> u64;

pub(super) unsafe extern "win64" fn parameter_hook(sets: *const *const *const u8, count: u16, key: u32) -> u64 {
    // SAFETY: the title's arguments, to its own code or to what is held to do the same.
    unsafe {
        if WANTED.get() == Some(0) {
            let was: Parameter = std::mem::transmute(PARAMETER_AS_WAS.load(Ordering::Relaxed));
            return was(sets, count, key);
        }
        u64::from(shader_parameter(sets, count, key))
    }
}

const PAGE_BYTES: usize = 4096;
const SHADER_PARAM_PAIR_BYTES: usize = 8;
const SHADER_PARAM_LANES: u32 = 8;
const SHADER_PARAM_BLOCK_BYTES: usize = SHADER_PARAM_PAIR_BYTES * SHADER_PARAM_LANES as usize;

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
