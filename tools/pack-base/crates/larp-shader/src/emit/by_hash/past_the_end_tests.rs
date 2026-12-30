use super::{Code, S_NOP, apply_code_rules};

/// `s_mov_b32 s0..s5, 0`, and the end.
fn program() -> Vec<u8> {
    let words = (0..6u32).map(|s| 0xBE80_0380 | s << 16).chain([0xBF81_0000]);
    words.flat_map(u32::to_le_bytes).collect()
}

fn texts(code: &[u8]) -> Vec<(usize, String)> {
    let all = crate::gfx10::decode(code).unwrap();
    all.iter().map(|i| (i.offset, i.text(false))).collect()
}

static LONGER: [Code; 1] = [Code {
    len: 28,
    fnv: 0,
    from: 4,
    to: 12,
    every_host: true,
    // s_mov_b32 s10..s12, 0
    words: &[0xBE8A_0380, 0xBE8B_0380, 0xBE8C_0380],
}];

/// More words than the stretch holds stand behind the program's end; it is left by a branch, and what is behind it goes on as before.
#[test]
fn words_that_do_not_fit_go_behind_the_end() {
    let mut code = program();
    apply_code_rules(&mut code, &LONGER);
    let words: Vec<u32> = code.chunks(4).map(|w| u32::from_le_bytes(w.try_into().unwrap())).collect();
    assert_eq!(words[2], S_NOP);
    let (at, text): (Vec<_>, Vec<_>) = texts(&code).into_iter().unzip();
    // (the title's at 4 and 8 are gone)
    assert_eq!(at, [0, 4, 12, 16, 20, 24, 28, 32, 36, 40]);
    assert!(text[1].starts_with("s_branch") && text[9].starts_with("s_branch"), "{text:?}");
    assert_eq!(text[6..9], ["s_mov_b32 s10, 0", "s_mov_b32 s11, 0", "s_mov_b32 s12, 0"]);
    // from the last one back to 12: 40 + 4 - 4 * 8
    assert_eq!(words[10], 0xBF82_0000 | 0xFFF8);
    assert_eq!(words[1], 0xBF82_0000 | 5);
}

/// Words that fit stay in their place, and the code as long as it was.
#[test]
fn words_that_fit_stay_in_place() {
    static FITS: [Code; 1] = [Code { len: 28, fnv: 0, from: 4, to: 12, every_host: true, words: &[0xBE8A_0380] }];
    let mut code = program();
    apply_code_rules(&mut code, &FITS);
    assert_eq!(code.len(), program().len());
    assert_eq!(texts(&code)[1..3], [(4, "s_mov_b32 s10, 0".to_owned()), (8, "s_nop 0x0000".to_owned())]);
}
