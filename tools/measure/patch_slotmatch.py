"""Adds VICTORY_SLOT_MATCH to draw.rs slots_text (diag): every stage of every draw, only matching ~slot lines."""
import sys
NL = chr(92) + 'n'
p = sys.argv[1]
s = open(p, encoding='utf-8').read()


def rep(old, new):
    global s
    assert s.count(old) == 1, old[:80]
    s = s.replace(old, new)


rep("""        if !compute && !list_slots().is_empty() {
            text.push_str(&self.slots_text());""", """        if !compute && (!list_slots().is_empty() || !slot_match().is_empty()) {
            text.push_str(&self.slots_text());""")
rep("""        let wanted = list_slots();
        let Some(p) = crate::pipeline::host_pipeline(self.pipeline as This) else {
            return String::new();
        };
        let Some(stage) = p.stages.iter().find(|s| wanted.iter().any(|w| s.shader.hash.starts_with(w.as_str())))
        else {
            return String::new();
        };
""", """        let wanted = list_slots();
        let matching = slot_match();
        let Some(p) = crate::pipeline::host_pipeline(self.pipeline as This) else {
            return String::new();
        };
        // VICTORY_SLOT_MATCH: every stage of every draw, only the slot lines
        // that name a texture matching one of its words (to find which draw
        // picks a given texture by index).
        let stages: Vec<_> = p
            .stages
            .iter()
            .filter(|s| {
                (wanted.is_empty() && !matching.is_empty())
                    || wanted.iter().any(|w| s.shader.hash.starts_with(w.as_str()))
            })
            .collect();
        if stages.is_empty() {
            return String::new();
        }
""")
rep("""        let t = stage.translated();
        let mut text = String::new();
        let entry = |slot: u8, dwords: u32| -> Option<View> {""", """        let mut text = String::new();
        if !matching.is_empty() {
            for root in self.roots_ref(false).iter() {
                let Root::Constants(words) = root else { continue };
                for (i, &index) in words.iter().enumerate() {
                    let names = index != 0
                        && heap
                            .handle(index)
                            .and_then(crate::descriptor::view)
                            .as_ref()
                            .is_some_and(crate::descriptor::host::is_texture_view);
                    if names {
                        text.push_str(&Self::slot_line(heap, "rootconst", i * 4, index));
                    }
                }
            }
        }
        for stage in stages {
        let t = stage.translated();
        let entry = |slot: u8, dwords: u32| -> Option<View> {""")
rep("""            if at + 64 <= len {
                Self::slot_words(&mut text, heap, "G", base + at, 64);
            }
        }
        text
    }""", """            if at + 64 <= len {
                Self::slot_words(&mut text, heap, "G", base + at, 64);
            }
        }
        }
        if !matching.is_empty() {
            let kept: String = text
                .split('""" + NL + """')
                .filter(|l| l.contains("~slot") && matching.iter().any(|m| l.to_ascii_lowercase().contains(m.as_str())))
                .map(|l| format!(""" + '"' + NL + """{l}"))
                .collect();
            return kept;
        }
        text
    }""")
rep("""fn list_slots() -> &'static [String] {""", """fn slot_match() -> &'static [String] {
    static LIST: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    LIST.get_or_init(|| {
        std::env::var("VICTORY_SLOT_MATCH")
            .unwrap_or_default()
            .split(',')
            .map(|s| s.trim().to_ascii_lowercase())
            .filter(|s| !s.is_empty())
            .collect()
    })
}

#[cfg(feature = "diagnostics")]
fn list_slots() -> &'static [String] {""")
open(p, 'w', encoding='utf-8').write(s)
print('ok')
