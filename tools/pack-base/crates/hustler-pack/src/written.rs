//! Programs written by hand in the place of the game's own: `make-pack --written <folder>`, with `<hash>.<stage>.dxil` for each, compiled from the
//! HLSL several of the older layer's forks have (`shaders/replace` there, whose README says what such a program may read).
//!
//! It keeps to what the translation of the game's program reads when that one looks for every view through the lists of the tables. So the game's
//! program is translated so nevertheless, and only its code is taken away. Views of buffers it wants whole, none shown another way. Where the
//! translation takes a buffer by its address and the program by its number, `<hash>.<stage>.numbers` says so, a line each: table, entry. With
//! `<hash>.<stage>.packed.dxil` the words of the lists have where a buffer begins behind a multiple of 16 bytes in them (bits 28 and 29), for a
//! program made from such a translation.
use std::collections::BTreeMap;
use std::path::Path;

use hustler_pc::render::bindings::Bindings;
use hustler_pc::render::desc::Stage;
use hustler_pc::render::{pack, translated};
use larp_shader::emit::{self, EVERY_ENTRY, HostShader};

use super::Made;

/// The words of a record in a table.
const RECORD: u32 = 8;

/// One of them.
pub(super) struct Written {
    code: Vec<u8>,
    packed: bool,
    numbers: Vec<(u8, u32)>,
}

/// The programs of a folder.
pub(super) fn read(folder: &Path) -> Result<BTreeMap<(u64, Stage), Written>, String> {
    let of = |e: std::io::Error| format!("{}: {e}", folder.display());
    let mut all = BTreeMap::new();
    for file in std::fs::read_dir(folder).map_err(of)? {
        let path = file.map_err(of)?.path();
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or_default();
        if let Some((program, packed)) = named(name) {
            let beside = folder.join(format!("{}.numbers", pack::file(program.0, program.1)));
            let numbers = if beside.exists() { numbers(&std::fs::read_to_string(&beside).map_err(of)?)? } else { Vec::new() };
            all.insert(program, Written { code: std::fs::read(&path).map_err(of)?, packed, numbers });
        }
    }
    Ok(all)
}

fn numbers(text: &str) -> Result<Vec<(u8, u32)>, String> {
    let one = |line: &str| line.split_once(' ').and_then(|(table, entry)| Some((table.parse().ok()?, entry.parse().ok()?)));
    text.lines().map(|line| one(line).ok_or_else(|| format!("no table and entry: `{line}`"))).collect()
}

/// The program a file is, by its name, and whether it wants the words packed.
fn named(file: &str) -> Option<((u64, Stage), bool)> {
    let file = file.strip_suffix(".dxil")?;
    let (file, packed) = file.strip_suffix(".packed").map_or((file, false), |file| (file, true));
    let (hash, stage) = file.split_once('.')?;
    let stage = match stage {
        "compute" => Stage::Compute,
        "pixel" => Stage::Pixel,
        _ => return None,
    };
    Some(((u64::from_str_radix(hash, 16).ok().filter(|_| hash.len() == 16)?, stage), packed))
}

/// `written` in the place of the program in `container`.
pub(super) fn made(container: &[u8], written: &Written) -> Result<Made, String> {
    let host = emit::with_direct_tables(false, || emit::with_promote_cbvs_disabled(|| emit::translate(container))).map_err(|e| format!("the game's own does not translate, so nobody knows what it reads: {e}"))?;
    let mut host = through_lists(host, &written.numbers)?;
    host.packed_shifts = written.packed;
    let data = translated::write(&host).map_err(|e| format!("no binding data: {e}"))?;
    let bindings = Bindings::read(&data).map_err(|e| format!("the renderer refuses it: {e}"))?;
    Ok(Made { data, code: written.code.clone(), bindings: Some(bindings) })
}

/// What `host` reads, with every view it shows another way as one the program takes by its number, and `numbers` too.
fn through_lists(mut host: HostShader, numbers: &[(u8, u32)]) -> Result<HostShader, String> {
    if host.packed_shifts || host.direct_tables || host.promoted_bundle != 0 {
        return Err("its translation has views of its own".to_owned());
    }
    for (slot, word) in std::mem::take(&mut host.half_views) {
        if word % RECORD != 0 {
            return Err(format!("a view at word {word} of a table"));
        }
        host.slot_views.push((slot, word / RECORD));
    }
    host.half_accesses = 0;
    host.slot_views.extend(numbers);
    if host.slot_views.iter().any(|v| v.1 == EVERY_ENTRY) {
        return Err("a table read at places the program works out".to_owned());
    }
    host.slot_views.sort_unstable();
    host.slot_views.dedup();
    Ok(host)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_is_a_program_by_its_whole_name() {
        assert_eq!(named("2dc364df5d3278b8.compute.dxil"), Some(((0x2dc3_64df_5d32_78b8, Stage::Compute), false)));
        assert_eq!(named("7c649c422f6208e4.pixel.dxil"), Some(((0x7c64_9c42_2f62_08e4, Stage::Pixel), false)));
        assert_eq!(named("39f0e9aeb156a61c.compute.packed.dxil"), Some(((0x39f0_e9ae_b156_a61c, Stage::Compute), true)));
        for other in ["2dc364df5d3278b8.compute.hlsl", "2dc364df.compute.dxil", "2dc364df5d3278b8.dxil", "2dc364df5d3278b8.mesh.dxil", "2dc364df5d3278b8.compute.dxil.old"] {
            assert_eq!(named(other), None, "{other}");
        }
    }
}
