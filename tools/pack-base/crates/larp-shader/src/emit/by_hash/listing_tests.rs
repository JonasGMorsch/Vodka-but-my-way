/// Writes the instructions of a program of `HUSTLER_TEST_SHADERS` (`created-shaders.bin`) down, for people: `HUSTLER_TEST_HASH` says which, a folder in
/// `HUSTLER_TEST_TO` where.
#[test]
#[ignore = "for people"]
fn a_programs_code_as_text() {
    let var = |n: &str| std::env::var(n).expect("see the comment");
    let file = std::fs::read(var("HUSTLER_TEST_SHADERS")).unwrap();
    let mut rest = file.strip_prefix(b"VICPSHD1").unwrap();
    let wanted: Vec<u64> = var("HUSTLER_TEST_HASH").split(',').map(|h| u64::from_str_radix(h, 16).unwrap()).collect();
    while let Some((len, behind)) = rest.split_first_chunk::<4>() {
        let Some((record, next)) = behind.split_at_checked(u32::from_le_bytes(*len) as usize) else { break };
        rest = next;
        let container = crate::dxbc::Container::parse(record).unwrap();
        let hash = super::hash(&container);
        if wanted.contains(&hash) {
            let program = crate::native::native_programs(container.part(crate::dxbc::FourCC(*b"DXIL")).unwrap().data).unwrap().remove(0);
            let code = &program.code;
            let all = crate::gfx10::decode(code).unwrap();
            let text: String = all.iter().map(|i| format!("{:#06x} {}\n", i.offset, i.text(true))).collect();
            std::fs::write(format!("{}/{hash:016x}.txt", var("HUSTLER_TEST_TO")), format!("len {} fnv {:#018x}\n{text}", code.len(), super::code_key(code))).unwrap();
        }
    }
}
