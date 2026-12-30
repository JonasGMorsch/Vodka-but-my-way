//! Programs translated by the older layer's translator (`larp-shader`) as the renderer wants them: for `make-pack`, which makes a whole pack
//! of them, and for the few the renderer makes itself ([`super::own`]).
//!
//! [`write`]: the binding data that stands before a program's code in the pack (`bindings.rs`, tag `VSH5`): what that layer's cache of
//! translations keeps beside a program (`larp-gpu`, `shader_cache.rs`, `encode`), without the code, and with a row for every structure rays
//! are traced through.
use larp_shader::emit::sites::{RTAS_VIEWS, SLOT_RTAS, USER_RTAS};
use larp_shader::emit::{self, HostShader, USER_ZERO};
use larp_shader::native::{HwStage, RootType};

/// The slots of the renderer's view heap (`views.rs`): the numbers are built into the programs.
const VIEWS: u32 = 1_000_000;
const TITLE_VIEWS: u32 = 606_782;

/// The cards programs are made for: `make-pack --card` and the renderer's own programs ([`super::own`]).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Card {
    /// Any AMD card, or an AMD card of a family not named below.
    #[default]
    Amd,
    Rdna2,
    Rdna3,
    Rdna4,
    Nvidia,
}

impl Card {
    /// The names `make-pack --card` takes.
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "amd" => Some(Self::Amd),
            "rdna2" => Some(Self::Rdna2),
            "rdna3" => Some(Self::Rdna3),
            "rdna4" => Some(Self::Rdna4),
            "nvidia" => Some(Self::Nvidia),
            _ => None,
        }
    }

    pub fn amd(self) -> bool {
        self != Self::Nvidia
    }
}

/// The glass program the older layer keeps out of the kill form since #1928 (VGLALALA's vodka-rdna #87): native AMD cards that are not RX 6000.
const GLASS_KILL_EXCLUSIONS: &[u64] = &[0xc5d4_ff74_b695_d1f2];

/// The facts the older layer publishes for `card` when it has found it (`larp-gpu`, `vendor.rs`), with its switches read the same way.
fn card_facts(card: Card, read: impl Fn(&str) -> Option<String>) -> emit::TranslatorFacts {
    let native = card.amd();
    // V7's measured choices for the RX 6000 cards: a profile for each heavy program, and loops without the parts that make a driver keep
    // registers in memory. Unset on the other cards; the switches still turn them.
    let rx_6000 = card == Card::Rdna2;
    let switch = |name: &str, default: bool| match read(name).as_deref().map(str::trim) {
        Some("1") => true,
        Some("0") => false,
        _ => default,
    };
    emit::TranslatorFacts {
        rdna3: card == Card::Rdna3,
        join_edges: switch("LARP_JOIN_EDGES", native),
        loop_exit: switch("LARP_LOOP_EXIT", rx_6000),
        loop_tails: switch("LARP_LOOP_TAILS", rx_6000),
        rdna2_tuning: switch("LARP_RDNA2_TUNING", rx_6000),
        uniform_first_lane: read("LARP_UNIFORM_FIRST_LANE").is_some_and(|v| v.trim() == "1"),
        kill_exclusions: if native && !rx_6000 { GLASS_KILL_EXCLUSIONS } else { &[] },
        promoted_cbv_shift: read("LARP_PROMOTED_CBV_SHIFT")
            .is_some_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "on" | "true" | "yes")),
        ..Default::default()
    }
}

/// Has the translator make programs for `card`: the widest wave and a few forms differ, some of them once more for the RX 6000, RX 7000 and
/// RX 9000 cards. Before the first program; that layer says the same when it has found the card (`larp-gpu`, `vendor.rs`).
pub fn for_card(card: Card) {
    let amd = card.amd();
    emit::set_host_amd(amd);
    emit::set_host_nvidia(!amd);
    emit::set_host_rdna2(card == Card::Rdna2);
    // (The RX 9000 allowlist of that layer: an RX 9070 XT as the card it knows.)
    let rx_9000 = card == Card::Rdna4;
    emit::set_host_rx_9000(if rx_9000 { 0x1002 } else { 0 }, if rx_9000 { 0x7550 } else { 0 });
    emit::set_translator_facts(card_facts(card, |key| std::env::var(key).ok()));
    emit::set_host_max_wave(if amd { 64 } else { 32 });
    emit::set_view_heap_limit(VIEWS - 1);
    emit::set_view_title_limit(TITLE_VIEWS);
}

/// Translates a program as it is.
pub fn translate(container: &[u8]) -> Result<HostShader, String> {
    emit::translate(container).map_err(|e| format!("not translated: {e}"))
}

/// The stages by their number in the data.
const STAGES: [HwStage; 8] = [HwStage::Ls, HwStage::Hs, HwStage::Es, HwStage::Gs, HwStage::Vs, HwStage::Ps, HwStage::Ms, HwStage::Cs];

/// The bytes a raw view begins before the title's address (`larp_shader`, `shader.rs`). The older layer binds root views from a multiple of
/// 16 bytes on; the renderer binds them at the address itself, so there are none.
const USER_VIEW_BIAS: u32 = 0x103;

fn root_code(root: RootType) -> u32 {
    match root {
        RootType::Constants => 0,
        RootType::Descriptor => 1,
        RootType::Table => 2,
        RootType::ImmediateSampler => 3,
        RootType::ResourceHeap => 4,
        RootType::SamplerHeap => 5,
        RootType::Other(USER_VIEW_BIAS) => 6 + USER_ZERO,
        RootType::Other(x) => 6 + x,
    }
}

/// The structures the program traces rays through: register, table, entry.
fn structures(s: &HostShader) -> Result<Vec<[u32; 4]>, String> {
    let mut rows = Vec::new();
    for k in 0..RTAS_VIEWS {
        let register = SLOT_RTAS + k;
        if !s.root_srvs.contains(&register) {
            continue;
        }
        let word = s.user_data.iter().find(|u| u.root == RootType::Other(USER_RTAS + u32::from(k)));
        let word = word.ok_or_else(|| format!("nothing says where structure {k} comes from"))?;
        if word.dword % 8 != 0 {
            return Err(format!("structure {k} at word {} of a table", word.dword));
        }
        // (The last one: whether it looks up the triangles it hits, as some written by hand do: then it names where they are, `u<register>`. The
        // translated ones read the console's copy of them.)
        rows.push([u32::from(register), u32::from(word.slot), word.dword / 8, s.root_uavs.contains(&register).into()]);
    }
    Ok(rows)
}

/// (One that follows addresses into the title's memory is refused: the older layer has copies of it in a directory, the renderer has none, and all
/// it read would be noughts. Those are programs that trace rays and look the triangle up in the console's structure; the renderer keeps triangles
/// beside its own, which the ones written for it read.)
pub fn write(s: &HostShader) -> Result<Vec<u8>, String> {
    if s.user_data.iter().any(|u| u.root == RootType::Other(emit::USER_MEMORY_BASE)) {
        return Err("it follows addresses into the title's memory".into());
    }
    let mut out = b"VSH5".to_vec();
    let word = |out: &mut Vec<u8>, v: u32| out.extend(v.to_le_bytes());
    fn rows<const N: usize>(out: &mut Vec<u8>, rows: impl ExactSizeIterator<Item = [u32; N]>) {
        out.extend((rows.len() as u32).to_le_bytes());
        rows.flatten().for_each(|v| out.extend(v.to_le_bytes()));
    }
    let stage = STAGES.iter().position(|&x| x == s.stage).ok_or("a stage without a number")?;
    word(&mut out, stage as u32);
    // The code stands behind the data, not in it.
    word(&mut out, 0);
    rows(&mut out, s.user_data.iter().map(|u| [u.index, u32::from(u.slot), root_code(u.root), u.dword]));
    rows(&mut out, s.samplers.iter().copied());
    let samplers = s.static_samplers.iter().map(|t| {
        let [u, v, w] = t.address;
        [t.filter, u, v, w, t.mip_lod_bias.to_bits(), t.max_anisotropy, t.comparison, t.border, t.min_lod.to_bits(), t.max_lod.to_bits()]
    });
    rows(&mut out, samplers);
    for slots in [&s.root_cbvs, &s.root_srvs, &s.root_uavs] {
        word(&mut out, slots.len() as u32);
        out.extend(slots);
    }
    let indexed = s.root_indexed_views.iter();
    rows(&mut out, indexed.map(|v| [u32::from(v.table_slot), u32::from(v.constant_slot), v.constant_dword, v.byte_offset, u32::from(v.shift)]));
    rows(&mut out, s.half_views.iter().map(|&(slot, dword)| [u32::from(slot), dword]));
    word(&mut out, s.half_accesses);
    s.lds_meetings.iter().for_each(|&n| word(&mut out, n));
    rows(&mut out, s.constant_reads.iter().map(|&(slot, dword, end, computed)| [u32::from(slot), dword, end, computed]));
    rows(&mut out, s.slot_views.iter().map(|&(slot, entry)| [u32::from(slot), entry]));
    rows(&mut out, s.promoted_cbvs.iter().map(|&(b, slot, entry)| [u32::from(b), u32::from(slot), entry]));
    let mut raw: Vec<[u32; 4]> = s.promoted_srvs.iter().map(|&(t, slot, entry, bytes)| [u32::from(t), u32::from(slot), entry, bytes]).collect();
    raw.extend(structures(s)?);
    rows(&mut out, raw.into_iter());
    rows(&mut out, s.promoted_table_srvs.iter().map(|&(t, slot, entry, shape)| [u32::from(t), u32::from(slot), entry, u32::from(shape)]));
    word(&mut out, u32::from(s.promoted_bundle));
    rows(&mut out, s.promoted_samplers.iter().map(|&(r, slot, first, count)| [u32::from(r), u32::from(slot), first, u32::from(count)]));
    rows(&mut out, s.promoted_table_uavs.iter().map(|&(u, slot, entry, shape)| [u32::from(u), u32::from(slot), entry, u32::from(shape)]));
    word(&mut out, u32::from(s.packed_shifts));
    word(&mut out, u32::from(s.raw_uav_shift_base));
    // (The reader steps over the digest.)
    let digest = blake3::hash(&out);
    out.extend(digest.as_bytes());
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cards_are_named_as_make_pack_names_them() {
        assert_eq!(["amd", "rdna2", "rdna3", "rdna4", "nvidia", "other"].map(Card::parse), [
            Some(Card::Amd),
            Some(Card::Rdna2),
            Some(Card::Rdna3),
            Some(Card::Rdna4),
            Some(Card::Nvidia),
            None,
        ]);
        assert_eq!([Card::Amd, Card::Rdna2, Card::Rdna3, Card::Rdna4, Card::Nvidia].map(Card::amd), [true, true, true, true, false]);
    }

    #[test]
    fn rdna3_packs_get_the_facts_the_usual_layer_publishes() {
        // What `larp-gpu` (`vendor.rs`) tells the translator for RX 6800, RX 7900, RX 9070, an unknown AMD card and an RTX.
        let none = |_: &str| None;
        let cards = [Card::Rdna2, Card::Rdna3, Card::Rdna4, Card::Amd, Card::Nvidia];
        let facts = cards.map(|c| card_facts(c, none));
        let has_glass = |f: emit::TranslatorFacts| f.kill_exclusions == &[0xc5d4_ff74_b695_d1f2];
        assert_eq!(facts.map(|f| (f.rdna3, f.join_edges, f.loop_exit, f.loop_tails, f.rdna2_tuning)), [
            (false, true, true, true, true),
            (true, true, false, false, false),
            (false, true, false, false, false),
            (false, true, false, false, false),
            (false, false, false, false, false),
        ]);
        assert_eq!(facts.map(has_glass), [false, true, true, true, false]);
        assert!(facts.iter().all(|f| !f.wine && !f.uniform_first_lane && !f.promoted_cbv_shift));
    }

    #[test]
    fn the_switches_are_read_as_the_usual_layer_reads_them() {
        fn facts_with(card: Card, values: &[(&str, &str)]) -> emit::TranslatorFacts {
            card_facts(card, |key| values.iter().find(|(k, _)| *k == key).map(|(_, v)| (*v).to_owned()))
        }
        // The default of an RX 6000 card turned off; on RX 7900 these turn the RX 6000 choices on.
        let rdna2 = facts_with(Card::Rdna2, &[("LARP_JOIN_EDGES", "0"), ("LARP_LOOP_EXIT", "0"), ("LARP_LOOP_TAILS", "0"), ("LARP_RDNA2_TUNING", "0")]);
        assert_eq!((rdna2.join_edges, rdna2.loop_exit, rdna2.loop_tails, rdna2.rdna2_tuning), (false, false, false, false));
        let rdna3 = facts_with(Card::Rdna3, &[("LARP_JOIN_EDGES", "0"), ("LARP_LOOP_EXIT", "1"), ("LARP_LOOP_TAILS", "1"), ("LARP_RDNA2_TUNING", "1")]);
        assert_eq!((rdna3.join_edges, rdna3.loop_exit, rdna3.loop_tails, rdna3.rdna2_tuning), (false, true, true, true));
        let flags = facts_with(Card::Rdna3, &[("LARP_UNIFORM_FIRST_LANE", "1"), ("LARP_PROMOTED_CBV_SHIFT", " On "), ("LARP_LOOP_EXIT", "yes")]);
        assert!(flags.uniform_first_lane && flags.promoted_cbv_shift && !flags.loop_exit);
    }
}
