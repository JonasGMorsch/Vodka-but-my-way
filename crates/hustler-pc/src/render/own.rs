//! Programs of the pack that one maker's cards are lost to, and ours in their place.
//!
//! The pack's programs are written anew by hand and compiled. One of them reads past what it was given on a RX 7900 XT, and the card is gone
//! (0x887A0006) seconds after the world is there: `bad01f53f53248e5`, which the older layers know for reading group memory nobody wrote
//! (`larp-shader`, `emit/by_hash/idle_lds_reads.rs`). Their translation of the game's own program does not. Nothing of the game's can come
//! with us, but the engine hands every program over when it makes a pipeline of it, while it starts: ours is translated then, once, and
//! kept beside the compiled pipelines. Until it is there the pack's does not run either: what it would have drawn is left out.
//!
//! `LARP_PC_RENDER_OWN=0`: the pack's run as they are, on every card; `1`: ours on every card.
use std::path::{Path, PathBuf};

use windows::Win32::Graphics::Direct3D12::ID3D12Device;

use super::bindings::Bindings;
use super::desc::Stage;
use super::{pack, rays, translated};

/// The programs AMD's cards are lost to.
const AMDS: [(u64, Stage); 1] = [(0xbad0_1f53_f532_48e5, Stage::Compute)];

/// The card the translator makes programs for ([`translated::Card`]).
fn card([maker, device]: [u32; 2]) -> translated::Card {
    if maker != 0x1002 {
        // (NVIDIA's own forms; another maker keeps the AMD ones it had.)
        return if maker == 0x10de { translated::Card::Nvidia } else { translated::Card::Amd };
    }
    if larp_shader::emit::rdna2_device(device) {
        translated::Card::Rdna2
    } else if super::created::is_rdna3(maker, device) {
        translated::Card::Rdna3
    } else if super::created::is_rdna4(maker, device) {
        translated::Card::Rdna4
    } else {
        translated::Card::Amd
    }
}

/// The name the start of the add-on for AMD looks for.
fn family([maker, device]: [u32; 2]) -> &'static str {
    match card([maker, device]) {
        translated::Card::Rdna2 => "rdna2",
        translated::Card::Rdna3 => "rdna3",
        translated::Card::Rdna4 => "rdna4",
        _ => "other",
    }
}

#[test]
fn the_start_is_told_the_family() {
    // RX 6800, RX 7900 XT, RX 9070 XT, RX 9060 XT, a Raphael's own, and another maker's with such a number.
    let all = [[0x1002, 0x73bf], [0x1002, 0x744c], [0x1002, 0x7550], [0x1002, 0x7590], [0x1002, 0x164e], [0x10de, 0x744c]];
    assert_eq!(all.map(family), ["rdna2", "rdna3", "rdna4", "rdna4", "other", "other"]);
}

/// Which programs are ours, and where they are.
#[derive(Default)]
pub(super) struct Own {
    folder: Option<PathBuf>,
    /// The card the translator is told ([`translated::for_card`]).
    card: translated::Card,
}

impl Own {
    /// For the card of `device`. `folder`: where this PC's pipelines are kept.
    pub(super) fn of(device: &ID3D12Device, folder: Option<&Path>) -> Self {
        let ids = rays::ids(device);
        super::created::for_card(ids);
        // (The start of the add-on for AMD reads this line, to have the pack made for the card.)
        tracing::info!(maker = format_args!("{:#06x}", ids[0]), device = format_args!("{:#06x}", ids[1]), "PC renderer: card family {}", family(ids));
        let wanted = wanted_for(ids[0], std::env::var("LARP_PC_RENDER_OWN").ok().as_deref());
        // (Without a place for them they are left out all the same: a card that is lost is worse than what they draw.)
        Self { folder: wanted.then(|| folder.map_or_else(std::env::temp_dir, Path::to_owned).join("own")), card: card(ids) }
    }

    /// The file of ours that is to run in the place of the pack's `hash`, whether it is there or not.
    pub(super) fn wanted(&self, hash: u64, stage: Stage) -> Option<PathBuf> {
        let folder = self.folder.as_ref().filter(|_| AMDS.contains(&(hash, stage)))?;
        Some(folder.join(format!("{hash:016x}.{}.dxil", pack::name(stage))))
    }

    /// Makes it of the game's own (`container`): how many bytes it has. It is bound as the pack's, so it must read the same things.
    pub(super) fn make(&self, hash: u64, stage: Stage, container: &[u8], theirs: &Bindings) -> Result<usize, String> {
        let file = self.wanted(hash, stage).ok_or("nobody wants it")?;
        // (The translator goes deep.)
        let code = std::thread::scope(|s| {
            let work = || {
                translated::for_card(self.card);
                let shader = translated::translate(container)?;
                let ours = Bindings::read(&translated::write(&shader)?)?;
                if ours == *theirs { Ok(shader.dxil) } else { Err("it reads other things than the pack's".to_owned()) }
            };
            let thread = std::thread::Builder::new().name("pc-own".into()).stack_size(256 << 20).spawn_scoped(s, work).map_err(|e| e.to_string())?;
            thread.join().unwrap_or_else(|_| Err("the translator panicked".to_owned()))
        })?;
        // (Under another name until it is whole.)
        let partial = file.with_extension(format!("{}.partial", std::process::id()));
        let written = std::fs::create_dir_all(file.parent().expect("a folder")).and_then(|()| std::fs::write(&partial, &code)).and_then(|()| std::fs::rename(&partial, &file));
        written.map_err(|e| format!("{}: {e}", file.display()))?;
        Ok(code.len())
    }
}

fn wanted_for(maker: u32, asked: Option<&str>) -> bool {
    match asked.map(str::trim) {
        Some("1") => true,
        Some("0") => false,
        _ => maker == rays::AMD,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BAD: (u64, Stage) = AMDS[0];

    fn at(name: &str) -> (PathBuf, Own) {
        let folder = std::env::temp_dir().join(format!("hustler_pc_own_{name}_{}", std::process::id()));
        (folder.clone(), Own { folder: Some(folder), card: translated::Card::Rdna3 })
    }

    #[test]
    fn the_translator_is_told_the_card() {
        // RX 6800, RX 7900 XTX, RX 9070 XT, the RX 7600M XT, an APU, an unknown AMD id, an RTX and an Intel card.
        let all = [
            [0x1002, 0x73bf],
            [0x1002, 0x744c],
            [0x1002, 0x7550],
            [0x1002, 0x73f0],
            [0x1002, 0x164e],
            [0x1002, 0xffff],
            [0x10de, 0x2684],
            [0x8086, 0x56a0],
        ];
        assert_eq!(
            all.map(card),
            [
                translated::Card::Rdna2,
                translated::Card::Rdna3,
                translated::Card::Rdna4,
                translated::Card::Rdna3,
                translated::Card::Amd,
                translated::Card::Amd,
                translated::Card::Nvidia,
                translated::Card::Amd,
            ]
        );
    }

    #[test]
    fn ours_run_on_amds_cards_unless_told_otherwise() {
        assert_eq!([(0x1002, None), (0x10de, None), (0x1002, Some("0")), (0x10de, Some("1"))].map(|(m, a)| wanted_for(m, a)), [true, false, false, true]);
        let (_, own) = at("which");
        assert!(own.wanted(BAD.0, BAD.1).is_some() && own.wanted(BAD.0, Stage::Pixel).is_none() && own.wanted(1, Stage::Compute).is_none());
        assert!(Own::default().wanted(BAD.0, BAD.1).is_none());
    }

    #[test]
    fn a_program_the_card_is_lost_to_waits_for_ours() {
        let (folder, own) = at("waits");
        let words = super::super::bindings::tests::Data::of(7).with_words(3).written();
        let programs = [(1, 3, 0, words.clone(), b"another".to_vec()), (BAD.0, 3, 0, words, b"the pack's".to_vec())];
        let pack = pack::tests::pack("own", &programs).with_own(own);
        assert!(pack.program(BAD.0, BAD.1).err().unwrap().contains("not made yet"));
        assert!(pack.waits(BAD.0, BAD.1) && !pack.waits(1, Stage::Compute));
        assert_eq!(&pack.program(1, Stage::Compute).unwrap().code[..], b"another");
        // What is no program of the game's makes none, and the pack's stays out.
        pack.met(BAD.0, BAD.1, b"no container");
        assert!(pack.program(BAD.0, BAD.1).is_err());
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("bad01f53f53248e5.compute.dxil"), b"ours, of the same bindings").unwrap();
        assert_eq!(&pack.program(BAD.0, BAD.1).unwrap().code[..], b"ours, of the same bindings");
        assert!(!pack.waits(BAD.0, BAD.1));
        drop(pack);
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// `HUSTLER_CONTAINERS=<folder>` has the game's own program as `<hash>.container`, `HUSTLER_PACK` is the pack.
    #[test]
    fn ours_reads_what_the_packs_does() {
        let (Some(containers), Some(real)) = (std::env::var_os("HUSTLER_CONTAINERS"), std::env::var_os("HUSTLER_PACK")) else { return };
        let (folder, own) = at("real");
        let pack = pack::Pack::open(Path::new(&real)).unwrap().with_own(own);
        for (hash, stage) in AMDS {
            let container = std::fs::read(Path::new(&containers).join(format!("{hash:016x}.container"))).unwrap();
            pack.met(hash, stage, &container);
            assert_eq!(&pack.program(hash, stage).unwrap().code[..4], b"DXBC");
        }
        drop(pack);
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
