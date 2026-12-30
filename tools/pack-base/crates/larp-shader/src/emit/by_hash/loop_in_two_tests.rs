use super::loop_in_two::TwoLoops;

/// A loop whose top (4) goes to its body (0x20) or far to the clearing (0x24), which the body falls into too.
fn program() -> Vec<u8> {
    let words: [u32; 15] = [
        0xBE80_0381, // 0x00 s_mov_b32 s0, 1
        0x9301_0002, // 0x04 s_mul_i32 s1, s2, s0
        0xBF85_0005, // 0x08 s_cbranch_scc1 0x20
        0xBE8C_1F00, // 0x0c s_getpc_b64 s[12:13]
        0x800C_FF0C, // 0x10 s_add_u32 s12, s12, literal
        0x0000_0014, // 0x14 (0x10 + 0x14 = 0x24)
        0x820D_800D, // 0x18 s_addc_u32 s13, s13, 0
        0xBE80_200C, // 0x1c s_setpc_b64 s[12:13]
        0xBE83_0380, // 0x20 s_mov_b32 s3, 0
        0x8100_8100, // 0x24 s_add_i32 s0, s0, 1
        0xBF09_0400, // 0x28 s_cmp_ge_u32 s0, s4
        0xBF85_0001, // 0x2c s_cbranch_scc1 0x34
        0xBF82_FFF4, // 0x30 s_branch 0x04
        0xBF81_0000, // 0x34 s_endpgm
        0xBF9F_0000, // 0x38 (behind the end)
    ];
    words.into_iter().flat_map(u32::to_le_bytes).collect()
}

fn texts(code: &[u8]) -> Vec<(usize, String)> {
    crate::gfx10::decode(code).unwrap().iter().map(|i| (i.offset, i.text(true))).collect()
}

#[test]
fn passes_without_samples_get_a_loop_of_their_own() {
    let title = program();
    let mut code = title.clone();
    TwoLoops { len: 0, fnv: 0, way: 0x14, pass: (0x24, 0x2c), top: (0x04, 0x08), after: 0x34 }.split(&mut code);
    let (was, is) = (texts(&title), texts(&code));
    let own: Vec<_> = is.iter().filter(|(at, _)| *at >= title.len()).map(|(at, t)| (*at, t.as_str())).collect();
    assert_eq!(
        own,
        [
            (0x3c, "s_add_i32 s0, s0, 1"),
            (0x40, "s_cmp_ge_u32 s0, s4"),
            (0x44, "s_cbranch_scc1 label_0034"),
            (0x48, "s_mul_i32 s1, s2, s0"),
            (0x4c, "s_branch label_003C"),
        ]
    );
    // Of the title's own instructions the far jump's literal is another, and nothing else.
    let kept: Vec<_> = is.into_iter().filter(|(at, _)| *at < title.len()).collect();
    assert_eq!(kept.iter().filter(|t| !was.contains(t)).map(|t| t.0).collect::<Vec<_>>(), [0x10]);
    assert_eq!(kept.len(), was.len());
}
