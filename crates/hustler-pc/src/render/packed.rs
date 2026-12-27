//! Pairs of a mesh program and a pixel program that hand each other the same numbers in fewer values.
//!
//! What the corners of a triangle hand on lies in values of four numbers each. The title's programs leave many of them half empty, and hand on numbers the pixel program behind
//! them never looks at. For a triangle of about a pixel that decides what it costs: on an RX 6800 1.05 ns with 6 values, 1.36 with 8, 2.08 with 11 and 2.49 with 14
//! ([`super::triangles_cost`]), and the pass into the engine's targets has 2.4 million of them, with 8.9 values each where 6.0 would do (12/27/2026).
//!
//! `victory-cache/scripts/pack_values.py` writes such pairs into a file. They are known by the two programs they stand for, byte for byte, and what those are bound to stays as it
//! is: only where a pipeline gets its codes ([`super::pipelines`]) does anybody know of it. A pair that is not in the file is taken as it was.
//!
//! `LARP_PC_PACKED_FILE=<file>`; without it there is none of this.
use std::collections::HashMap;
use std::ops::Range;
use std::sync::OnceLock;

use super::pack::{Code, Map};
use std::sync::Arc;

/// The sum a container has of all the rest of it.
type Sum = [u8; 16];

pub(super) struct File {
    map: Arc<Map>,
    all: HashMap<(Sum, Sum), [Range<usize>; 2]>,
}

fn sum(code: &[u8]) -> Option<Sum> {
    code.get(4..20).and_then(|s| s.try_into().ok()).filter(|s: &Sum| s.iter().any(|&b| b != 0))
}

/// The one that was asked for.
pub(super) fn asked() -> Option<&'static File> {
    static ASKED: OnceLock<Option<File>> = OnceLock::new();
    ASKED
        .get_or_init(|| {
            let path = std::env::var("LARP_PC_PACKED_FILE").ok().filter(|p| !p.trim().is_empty())?;
            match File::open(path.trim().as_ref()) {
                Ok(f) => {
                    tracing::info!("PC renderer: {} pairs of programs hand on their numbers in fewer values ({path})", f.all.len());
                    Some(f)
                }
                Err(why) => {
                    tracing::warn!("PC renderer: every pair of programs hands on what it did: {path}: {why}");
                    None
                }
            }
        })
        .as_ref()
}

impl File {
    /// `PACKED1` and how many, at 16 a row of 64 bytes for each (the sums of the two it stands for, and where each of the two codes is and how long), then the codes.
    pub(super) fn open(path: &std::path::Path) -> Result<File, String> {
        let map = Arc::new(Map::of(path)?);
        let b = map.bytes();
        if b.get(..8) != Some(b"PACKED1\0") {
            return Err("no file of that kind".into());
        }
        let long = |at: usize| b.get(at..at + 8).map(|w| u64::from_le_bytes(w.try_into().expect("eight")) as usize);
        let row = |n: usize| {
            let at = 16 + 64 * n;
            let part = |k: usize| {
                let (from, len) = (long(at + 32 + 16 * k)?, long(at + 40 + 16 * k)?);
                b.get(from..from.checked_add(len)?).map(|_| from..from + len)
            };
            let sums = (b.get(at..at + 16)?.try_into().ok()?, b.get(at + 16..at + 32)?.try_into().ok()?);
            Some((sums, [part(0)?, part(1)?]))
        };
        let all = (0..long(8).unwrap_or(0)).map(row).collect::<Option<HashMap<_, _>>>().ok_or("it ends too early")?;
        Ok(File { map, all })
    }

    /// The two that stand for these.
    pub(super) fn get(&self, first: &[u8], pixel: &[u8]) -> Option<[Code; 2]> {
        let of = self.all.get(&(sum(first)?, sum(pixel)?))?;
        Some(of.each_ref().map(|r| Code::of(&self.map, r.start, r.len())))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pair_is_known_by_both_its_programs() {
        let path = std::env::temp_dir().join(format!("hustler-packed-{}", std::process::id()));
        let code = |n: u8| [&b"DXBC"[..], &[n; 16], &[9; 12]].concat();
        let mut b = b"PACKED1\0".to_vec();
        b.extend(1u64.to_le_bytes());
        b.extend([[1u8; 16], [2; 16]].concat());
        b.extend([80u64, 32, 112, 32].iter().flat_map(|w| w.to_le_bytes()));
        b.extend([code(5), code(6)].concat());
        std::fs::write(&path, &b).unwrap();
        let f = File::open(&path).unwrap();
        let [first, pixel] = f.get(&code(1), &code(2)).unwrap();
        assert!(first[..] == code(5)[..] && pixel[..] == code(6)[..]);
        assert!(f.get(&code(2), &code(1)).is_none() && f.get(&code(1), &code(3)).is_none() && f.get(&code(0), &code(0)).is_none() && f.get(&[], &[]).is_none());
        // One that was cut off is no file.
        drop((first, pixel, f));
        std::fs::write(&path, &b[..b.len() - 1]).unwrap();
        assert!(File::open(&path).is_err());
        let _ = std::fs::remove_file(&path);
    }
}
