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

/// Has the translator make programs for one maker's cards (`amd`, or NVIDIA's): the widest wave and a few forms differ, some of them once more
/// for the RX 6000 cards (`rdna2`). Before the first program; that layer says the same when it has found the card (`larp-gpu`, `host.rs`).
pub fn for_card(amd: bool, rdna2: bool) {
    emit::set_host_amd(amd);
    emit::set_host_nvidia(!amd);
    emit::set_host_rdna2(amd && rdna2);
    // V7's measured choices for the RX 6000 cards (`larp-gpu`, `vendor.rs`): a profile for each heavy program, and loops without the parts that
    // make a driver keep registers in memory.
    let (native, rx_6000) = (amd, amd && rdna2);
    emit::set_translator_facts(emit::TranslatorFacts { join_edges: native, loop_exit: rx_6000, loop_tails: rx_6000, rdna2_tuning: rx_6000, ..Default::default() });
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
