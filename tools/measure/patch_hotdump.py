"""mem_dump: hot windows around the light structures' pointers (R375: records region > 512 MB skipped)."""
P = '@WORK@/victory-fork-privado-AMD-BR-main/crates/victory-gpu/src/frame.rs'
s = open(P, encoding='utf-8').read()


def rep(a, b):
    global s
    assert s.count(a) == 1, (s.count(a), a[:80])
    s = s.replace(a, b)


rep('''    let _ = std::fs::write(dir.join(format!("mem-frame-{frame}.txt")), format!("title_base {base:#x}\\nframe {frame}\\n"));
''', '')

rep('''    let image = (base as usize)..(base as usize + 0x0c00_0000);
    let title = 0x8_0000_0000usize..0x10_0000_0000;
    for pass in 0..4 {''', '''    let image = (base as usize)..(base as usize + 0x0c00_0000);
    let title = 0x8_0000_0000usize..0x10_0000_0000;
    // Hot windows (R375: the light records sat in a title region over
    // 512 MB, skipped): 8 MB around every address the light structures
    // point at, any size or kind of region, before everything else.
    let hot = light_pointers(base);
    let mut note = format!("title_base {base:#x}\\nframe {frame}\\n");
    for &h in &hot {
        let mut info: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
        // SAFETY: queries our own address space.
        unsafe { VirtualQuery(h as *const _, &mut info, std::mem::size_of::<MEMORY_BASIC_INFORMATION>()) };
        note.push_str(&format!(
            "hot {h:#x} region {:#x}+{:#x} state {:#x} protect {:#x} type {:#x}\\n",
            info.BaseAddress as usize, info.RegionSize, info.State, info.Protect, info.Type
        ));
    }
    let _ = std::fs::write(dir.join(format!("mem-frame-{frame}.txt")), &note);
    let mut windows: Vec<(usize, usize)> =
        hot.iter().map(|&h| ((h & !0xf_ffff).saturating_sub(4 << 20), (h & !0xf_ffff) + (4 << 20))).collect();
    windows.sort_unstable();
    let mut merged: Vec<(usize, usize)> = Vec::new();
    for (a, b) in windows {
        match merged.last_mut() {
            Some(last) if a <= last.1 => last.1 = last.1.max(b),
            _ => merged.push((a, b)),
        }
    }
    for &(a, b) in &merged {
        // 64 KB at a time: windows run into unmapped memory.
        let mut k = a;
        while k < b {
            let m = (b - k).min(0x1_0000);
            if crate::host::read_into(k as *const u8, &mut chunk[..m]) {
                let _ = out.write_all(&(k as u64).to_le_bytes());
                let _ = out.write_all(&(m as u64).to_le_bytes());
                let _ = out.write_all(&0u32.to_le_bytes());
                let _ = out.write_all(&0u32.to_le_bytes());
                let _ = out.write_all(&chunk[..m]);
                total += m as u64;
                pieces += 1;
            }
            k += m;
        }
    }
    for pass in 0..4 {''')

rep('''/// Writes the process's committed, readable memory''', '''/// Addresses the light structures point at (see [`light_records`]): the
/// records, candidates, entity flags and light-id tables, the occlusion
/// buffer, and each record's parts, owner and states and what those point at.
#[cfg(feature = "diagnostics")]
fn light_pointers(base: u64) -> Vec<usize> {
    let image = |va: u64| va - 0x1_4000_0000 + base;
    let u64_at = |at: u64| -> Option<u64> {
        let mut b = [0u8; 8];
        (at > 0x10000 && crate::host::read_into(at as *const u8, &mut b)).then(|| u64::from_le_bytes(b))
    };
    let mut hot = Vec::new();
    for g in [0x1_4898_2228u64, 0x1_4898_2248, 0x1_4898_2238, 0x1_4898_2258, 0x1_4898_2268, 0x1_4752_89b0, 0x1_4752_89a0] {
        hot.extend(u64_at(image(g)));
    }
    hot.extend(u64_at(image(0x1_4a02_4230) + 0xc8 + 0x18));
    hot.extend(u64_at(image(0x1_4928_e5e0)).and_then(|v| u64_at(v + 0x1d50)));
    if let Some(records) = u64_at(image(0x1_4898_2228)) {
        let count = u64_at(image(0x1_4898_2224)).map_or(0, |v| v as u32).min(1024) as u64;
        for r in 0..count {
            let rec = records + r * 0x50;
            for f in [0x20u64, 0x28, 0x30, 0x38] {
                let Some(p) = u64_at(rec + f) else { continue };
                hot.push(p);
                for g in [0u64, 8, 0x10, 0x30, 0x70, 0xa0, 0xd0] {
                    hot.extend(u64_at(p + g));
                }
            }
        }
    }
    let mut hot: Vec<usize> =
        hot.into_iter().filter(|&p| p > 0x10000 && p < 0x7fff_ffff_0000).map(|p| p as usize).collect();
    hot.sort_unstable();
    hot.dedup_by(|a, b| *a >> 20 == *b >> 20);
    hot
}

/// Writes the process's committed, readable memory''')

open(P, 'w', encoding='utf-8').write(s)
print('ok')
