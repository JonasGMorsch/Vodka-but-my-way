"""Slot dump (VICTORY_/LEONIDA_DUMP_SLOTS=1): every texture a listed shader's ~slot line names is saved (host copy, top
level) at the frame's present as frame-<n>-slot-<from>-<w>x<h>-f<fmt>.png/.raw. Applied to ours and guest."""
import sys
NL = chr(10)
TREES = [('@WORK@/victory-fork-privado-AMD-BR-main/crates/victory-gpu/src/', 'VICTORY'),
         ('@WORK@/guest-src/d3d12/crates/leonida-gpu/src/', 'LEONIDA')]
for src, P in TREES:
    cap = open(src + 'capture.rs', encoding='utf-8').read()
    assert 'fn note_slot' not in cap
    # 1) slot registry + note_slot, before note_target
    anchor = '/// Notes a title texture the frame being built renders to or writes.\n'
    assert cap.count(anchor) == 1
    cap = cap.replace(anchor, f'''/// Slot dump (`{P}_DUMP_SLOTS=1`, with a capture folder): the textures the `~slot` lines of the
/// frames listed name ({P}_LIST_SLOTS shaders), saved at the present as their host copy's top level:
/// `frame-<n>-slot-<from>-<w>x<h>-f<format>` (`.png` where it decodes, `.raw` always: rows of
/// elements, no padding). Which texture a draw reads differs between two runs.
static SLOTS: std::sync::Mutex<Vec<(String, std::sync::Arc<crate::resource::HostTexture>)>> =
    std::sync::Mutex::new(Vec::new());

pub(crate) fn note_slot(resource: crate::object::This, from: &str) {{
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if resource.is_null()
        || !*ON.get_or_init(|| folder().is_some() && crate::switch::on("{P}_DUMP_SLOTS"))
        || !listed(crate::queue::presented() + 1)
    {{
        return;
    }}
    let label: String = from.chars().map(|c| if c.is_ascii_alphanumeric() {{ c }} else {{ '_' }}).collect();
    let mut slots = SLOTS.lock().unwrap_or_else(|e| e.into_inner());
    if slots.len() < 2000
        && !slots.iter().any(|(l, c)| *l == label && std::sync::Arc::as_ptr(c) as usize == 0)
        && !slots.iter().any(|(l, _)| *l == label)
        && let Some(copy) = crate::resource::host_copy(resource)
    {{
        slots.push((label, copy));
    }}
}}

''' + anchor)
    # 2) dump them in dump_targets: reuse dump_one with a name override via a thread-local
    a = '    save_draw_dumps(frame);\n'
    assert cap.count(a) == 1
    cap = cap.replace(a, a + '''    let slots = std::mem::take(&mut *SLOTS.lock().unwrap_or_else(|e| e.into_inner()));
    if let Some(host) = crate::host::host() {
        for (label, copy) in &slots {
            let texture = &copy.texture;
            // SAFETY: a live resource.
            let d = unsafe { texture.GetDesc() };
            if d.SampleDesc.Count > 1 || d.Dimension != D3D12_RESOURCE_DIMENSION_TEXTURE2D {
                continue;
            }
            SLOT_NAME.with(|n| *n.borrow_mut() = Some(format!("slot-{label}")));
            let state = copy.state.load(std::sync::atomic::Ordering::Relaxed);
            dump_one(host, texture, state, frame, 0, std::ptr::null_mut(), &d);
            SLOT_NAME.with(|n| *n.borrow_mut() = None);
        }
    }
''')
    cap = cap.replace('fn dump_one(\n', '''thread_local! {
    /// The name part [`dump_one`] uses instead of `<i>-<resource>` (slot dumps), and that it also writes `.raw`.
    static SLOT_NAME: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

fn dump_one(\n''', 1)
    # names in dump_one: BC branch and plain branch
    old_bc = 'let name = format!("frame-{frame}-{i:02}-{resource:?}-{}x{}-f{}", d.Width, d.Height, d.Format.0);'
    assert cap.count(old_bc) == 1
    cap = cap.replace(old_bc, 'let name = SLOT_NAME.with(|n| n.borrow().clone()).map_or_else(|| format!("frame-{frame}-{i:02}-{resource:?}-{}x{}-f{}", d.Width, d.Height, d.Format.0), |s| format!("frame-{frame}-{s}-{}x{}-f{}", d.Width, d.Height, d.Format.0));')
    old_plain = '''            let name = format!(
                "frame-{frame}-{i:02}-{resource:?}-{}x{}-f{}",
                d.Width, d.Height, d.Format.0
            );'''
    assert cap.count(old_plain) == 1, src
    cap = cap.replace(old_plain, '''            let name = SLOT_NAME.with(|n| n.borrow().clone()).map_or_else(
                || format!("frame-{frame}-{i:02}-{resource:?}-{}x{}-f{}", d.Width, d.Height, d.Format.0),
                |s| format!("frame-{frame}-{s}-{}x{}-f{}", d.Width, d.Height, d.Format.0),
            );''')
    # raw rows for slot dumps of non-BC formats: right after `let rows = ...pitch * f.Height...` (plain path)
    old_rows = '        let rows = std::slice::from_raw_parts(data.cast::<u8>(), pitch * f.Height as usize);\n'
    assert cap.count(NL + old_rows) == 1
    cap = cap.replace(NL + old_rows, NL + old_rows + '''        if let (Some(s), Some(folder)) = (SLOT_NAME.with(|n| n.borrow().clone()), folder()) {
            let row = (f.RowPitch as usize).min(pitch);
            let mut raw = Vec::with_capacity(row * f.Height as usize);
            for y in 0..f.Height as usize {
                raw.extend_from_slice(&rows[y * pitch..y * pitch + row]);
            }
            let _ = std::fs::write(folder.join(format!("frame-{frame}-{s}-{}x{}-f{}.raw", d.Width, d.Height, d.Format.0)), &raw);
        }
''')
    open(src + 'capture.rs', 'w', encoding='utf-8', newline='').write(cap)
    dr = open(src + 'draw.rs', encoding='utf-8').read()
    # 3) note the slot's texture in slot_line
    old = '''        let title = heap.handle(index).and_then(crate::descriptor::view);
        let host: String = heap'''
    assert dr.count(old) == 1, src
    dr = dr.replace(old, '''        let title = heap.handle(index).and_then(crate::descriptor::view);
        match title.as_ref() {
            Some(View::Placed(false, r, d)) if r[0] != 1 => {
                let address = u64::from(d[10]) | u64::from(d[11]) << 32;
                if let Some(this) = crate::resource::texture_at_made(address, r) {
                    crate::capture::note_slot(this, &format!("{from}+{at:#x}"));
                }
            }
            Some(View::Shader(r, _)) if crate::resource::texture_memory(*r as This).is_some() => {
                crate::capture::note_slot(*r as This, &format!("{from}+{at:#x}"));
            }
            _ => {}
        }
        let host: String = heap''')
    open(src + 'draw.rs', 'w', encoding='utf-8', newline='').write(dr)
    print('ok', src)
