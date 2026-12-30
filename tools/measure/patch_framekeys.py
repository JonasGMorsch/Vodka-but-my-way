"""VICTORY_KEYS frame entries (f<frame>[-<frame>]:<key>) + VICTORY_CAPTURE_POW2 gate."""
ROOT = '@WORK@/victory-fork-privado-AMD-BR-main/crates/'


def patch(path, pairs):
    s = open(ROOT + path, encoding='utf-8').read()
    for old, new in pairs:
        assert s.count(old) == 1, (path, old[:70])
        s = s.replace(old, new)
    open(ROOT + path, 'w', encoding='utf-8').write(s)
    print('ok', path)


patch('victory-gpu/src/frame.rs', [(
"""/// Frames begun so far (frame waits that ended).
pub(crate) fn current() -> u64 {""",
"""/// Frames begun so far, for other crates (the scripted keys' frame
/// entries): the same count the capture's frame numbers use.
pub fn begun() -> u64 {
    current()
}

/// Frames begun so far (frame waits that ended).
pub(crate) fn current() -> u64 {""")])

patch('victory-gpu/src/capture.rs', [(
"""    folder().is_some() && (n.is_power_of_two() || listed(n) || before_world || in_world)
}""",
"""    folder().is_some() && (n.is_power_of_two() && pow2() || listed(n) || before_world || in_world)
}

/// Whether frames 1, 2, 4 ... are saved too (`VICTORY_CAPTURE_POW2=1`; off
/// by default: each is a stall at start, and they show menus and loading).
fn pow2() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_CAPTURE_POW2").is_some_and(|v| v == "1"))
}""")])

patch('victory-hle/src/modules/gameinput.rs', [
("""    /// Debugging aid: `VICTORY_KEYS=<seconds>:<key>,...` holds each key for
    /// 0.2 s that long after input starts (`<from>-<to>:<key>`: all that
    /// time), with or without focus. A key is a""",
"""    /// Debugging aid: `VICTORY_KEYS=<seconds>:<key>,...` holds each key for
    /// 0.2 s that long after input starts (`<from>-<to>:<key>`: all that
    /// time), with or without focus. `f<frame>:<key>` holds it from that
    /// frame (the capture's frame numbers) for 10 frames
    /// (`f<from>-<to>:<key>`: those frames). A key is a"""),
("""        static SCRIPT: LazyLock<(Instant, Vec<(Duration, Duration, u8)>)> = LazyLock::new(|| {""",
"""        static FRAMES: LazyLock<Vec<(u64, u64, u8)>> = LazyLock::new(|| {
            let list = std::env::var("VICTORY_KEYS").unwrap_or_default();
            list.split(',')
                .filter_map(|entry| {
                    let (at, key) = entry.split_once(':')?;
                    let at = at.trim().strip_prefix('f')?;
                    let vk = key_code(key.trim())?;
                    let (from, to) = match at.split_once('-') {
                        Some((from, to)) => (from.trim().parse().ok()?, to.trim().parse().ok()?),
                        None => {
                            let from: u64 = at.trim().parse().ok()?;
                            (from, from + 10)
                        }
                    };
                    Some((from, to, vk))
                })
                .collect()
        });
        static SCRIPT: LazyLock<(Instant, Vec<(Duration, Duration, u8)>)> = LazyLock::new(|| {"""),
("""        let (start, keys) = &*SCRIPT;
        let now = start.elapsed();
        keys.iter()
            .filter(|&&(from, to, _)| (from..to).contains(&now))
            .map(|&(_, _, vk)| vk)
            .collect()
    }""",
"""        let (start, keys) = &*SCRIPT;
        let now = start.elapsed();
        let frame = victory_gpu::frame::begun();
        keys.iter()
            .filter(|&&(from, to, _)| (from..to).contains(&now))
            .map(|&(_, _, vk)| vk)
            .chain(FRAMES.iter().filter(|&&(from, to, _)| (from..to).contains(&frame)).map(|&(_, _, vk)| vk))
            .collect()
    }

    /// A scripted key's virtual-key code (see [`scripted`]).
    fn key_code(key: &str) -> Option<u8> {
        Some(match key {
            "Enter" => 0x0D,
            "Esc" => 0x1B,
            "Tab" => 0x09,
            "Back" => 0x08,
            "Up" => 0x26,
            "Down" => 0x28,
            "Left" => 0x25,
            "Right" => 0x27,
            k if k.len() == 1 && k.as_bytes()[0].is_ascii_alphanumeric() => k.as_bytes()[0].to_ascii_uppercase(),
            _ => return None,
        })
    }"""),
])
