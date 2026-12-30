//! What keeps the ray-traced reflections and the light around still: the entries of `few_rays.rs` and `young_light.rs`, and the programs whose
//! products stay finite.
use super::{Code, code_rules_for};

const REFLECTIONS: (usize, u64) = (8512, 0x425f_4f8e_ab8c_7578); // 71883e40620a567a
const REFLECTIONS_FULL: (usize, u64) = (8768, 0xe827_beb1_db4e_c962); // 4031c6c05fa7ec48
const PROBES: (usize, u64) = (7808, 0xe36f_ad00_adf6_e332); // 34fb51b8a0312e82

fn rules((len, fnv): (usize, u64)) -> Vec<&'static Code> {
    code_rules_for(len, fnv).collect()
}

/// `words` as instructions, each whole. (The decoder reads up to an `s_endpgm`.)
fn texts(words: &[u32]) -> Vec<String> {
    let code: Vec<u8> = words.iter().copied().chain([0xBF81_0000]).flat_map(u32::to_le_bytes).collect();
    let insts = crate::gfx10::decode(&code).unwrap();
    assert!(insts.iter().all(|i| i.name().is_some()));
    assert_eq!(4 * insts.iter().map(|i| i.words.len()).sum::<usize>(), code.len());
    insts[..insts.len() - 1].iter().map(|i| i.text(true)).collect()
}

#[test]
fn a_mean_of_few_rays_is_not_certain() {
    let rule = rules(REFLECTIONS).into_iter().find(|r| r.from == 0xCD4).expect("the entry");
    assert_eq!(rule.words.len() * 4, rule.to - rule.from);
    let text = texts(rule.words);
    assert!(text[0].contains("v_fmac_f32 v34, v39, v36") && text[1].contains("v_sqrt_f32 v17, v34"), "{text:?}");
}

#[test]
fn a_pixel_just_come_into_view_takes_more_rays() {
    for (program, places) in [
        (REFLECTIONS, &[0x1800, 0x1B4C, 0x1C6C][..]),
        (REFLECTIONS_FULL, &[0x105C, 0x1C64, 0x1EAC, 0x1EBC]),
        (PROBES, &[0x1138, 0x11D8, 0x14D4]),
    ] {
        let rules = rules(program);
        for &at in places {
            let rule = rules.iter().find(|r| r.from == at).unwrap_or_else(|| panic!("no entry at {at:#x}"));
            assert!(rule.every_host);
            texts(rule.words);
        }
    }
}

/// Two entries over the same words would undo each other.
#[test]
fn no_two_entries_of_a_program_meet() {
    for program in [REFLECTIONS, REFLECTIONS_FULL, PROBES] {
        let mut places: Vec<_> = rules(program).iter().map(|r| (r.from, r.to)).collect();
        places.sort_unstable();
        assert!(places.windows(2).all(|w| w[0].1 <= w[1].0), "{places:x?}");
    }
}

/// A denoiser spreads what is no number and keeps it: its products are the console's, whatever the others may do.
#[test]
fn the_denoisers_products_stay_finite() {
    use crate::emit::{CLASS_CONE_MUL, FAST_FP, FAST_MUL_LEGACY, shader_opt};
    let fast = FAST_FP | FAST_MUL_LEGACY | CLASS_CONE_MUL;
    let of = |hash| {
        let _in = super::enter_lowering(super::lowering_of(hash));
        shader_opt()
    };
    assert_ne!(of(1) & fast, 0, "a program of no list");
    for hash in [0x7188_3e40_620a_567a, 0x4031_c6c0_5fa7_ec48, 0x488b_12f5_81b3_7bfc] {
        assert_eq!(of(hash), of(1) & !fast, "{hash:016x}");
    }
}

/// And so are those of a program `make-pack`'s list says it of.
#[test]
fn a_program_can_be_asked_for_with_exact_products() {
    use crate::emit::{CLASS_CONE_MUL, FAST_FP, FAST_MUL_LEGACY, shader_opt, with_exact_products};
    let (all, fast) = (shader_opt(), FAST_FP | FAST_MUL_LEGACY | CLASS_CONE_MUL);
    assert_ne!(all & fast, 0);
    assert_eq!(with_exact_products(true, shader_opt), all & !fast);
    assert_eq!((with_exact_products(false, shader_opt), shader_opt()), (all, all));
}
