"""VICTORY_LIGHT_LOG=1 (diag): per frame, the title's light-list globals. Loader publishes VICTORY_TITLE_BASE."""
ROOT = '@WORK@/victory-fork-privado-AMD-BR-main/crates/'


def patch(path, pairs):
    s = open(ROOT + path, encoding='utf-8').read()
    for old, new in pairs:
        assert s.count(old) == 1, (path, old[:70])
        s = s.replace(old, new)
    open(ROOT + path, 'w', encoding='utf-8').write(s)
    print('ok', path)


patch('victory-loader/src/windows.rs', [(
"""    if !loaded.info.is_dll() {
        // SAFETY: just mapped, and no title code has run.
        unsafe { crate::tls::redirect(loaded.base(), &loaded.info) }?;
    }""",
"""    if !loaded.info.is_dll() {
        // SAFETY: just mapped, and no title code has run.
        unsafe { crate::tls::redirect(loaded.base(), &loaded.info) }?;
        // Where the title's own image lies, for diagnostics that read its
        // globals (`VICTORY_LIGHT_LOG`).
        // SAFETY: set once, before any title thread runs; nothing of ours
        // reads it concurrently (it is read lazily, from the first frame).
        unsafe { std::env::set_var("VICTORY_TITLE_BASE", format!("{:#x}", loaded.base())) };
    }""")])

patch('victory-gpu/src/frame.rs', [
("""        let frame = FRAME.fetch_add(1, Ordering::Relaxed) + 1;
        pace::begun();""",
"""        let frame = FRAME.fetch_add(1, Ordering::Relaxed) + 1;
        pace::begun();
        #[cfg(feature = "diagnostics")]
        light_log(frame);"""),
("""/// Frames begun so far, for other crates""",
"""/// `VICTORY_LIGHT_LOG=1` (diagnostics): at each frame's start, the title's
/// light-list globals (title build GTA6 1.0.2.1, image base 0x140000000):
/// the source container's count (0x148b08c9c, read by the gather 0x144e4f7f0
/// that fn 0x140956cd0 calls), the per type and pass counts the deferred
/// light renderer draws by (0x148d33820..0x148d3388c), and the four lists'
/// totals (0x148d338a0..0x148d338ac; records 0x5c/0x50/0x54/0x58 bytes).
/// Found for the phone screen's light (R353-R356): drawn in one setup,
/// never issued in another.
#[cfg(feature = "diagnostics")]
fn light_log(frame: u64) {
    static BASE: std::sync::OnceLock<Option<u64>> = std::sync::OnceLock::new();
    let Some(base) = *BASE.get_or_init(|| {
        if !std::env::var_os("VICTORY_LIGHT_LOG").is_some_and(|v| v == "1") {
            return None;
        }
        let b = std::env::var("VICTORY_TITLE_BASE").ok()?;
        u64::from_str_radix(b.trim().trim_start_matches("0x"), 16).ok()
    }) else {
        return;
    };
    let read = |va: u64| -> u32 {
        let mut word = [0u8; 4];
        if crate::host::read_into((base + (va - 0x1_4000_0000)) as *const u8, &mut word) {
            u32::from_le_bytes(word)
        } else {
            u32::MAX
        }
    };
    let source = read(0x1_48b0_8c9c);
    let counts: Vec<u32> = (0..28).map(|i| read(0x1_48d3_3820 + i * 4)).collect();
    let totals: Vec<u32> = (0..4).map(|i| read(0x1_48d3_38a0 + i * 4)).collect();
    tracing::info!("lights frame {frame} source {source} totals {totals:?} counts {counts:?}");
}

/// Frames begun so far, for other crates"""),
])
