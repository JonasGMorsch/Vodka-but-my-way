//! Which records of a closed zlib segment had their bytes checked before.
//!
//! A record's bytes are checked against the CRC of its index entry when it is
//! read. That finds what a run killed while writing, or a power cut, left
//! behind, and such a record is bad at its first read or never: the check of
//! every later read costs 1.5 ms of a frame and finds nothing. So each
//! record is checked once, and the ones that passed are kept beside the
//! segment (`zlib-<id>.chk`: a magic, then 8 bytes a record).
//!
//! Only of a segment last written [`SETTLED`] ago: the bytes of a newer one
//! may have been checked in the file cache and still be lost on the way to
//! the disk.

use std::collections::HashSet;
use std::hash::{BuildHasherDefault, Hasher};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use larp_core::sync::{Mutex, RwLock};

const MAGIC: &[u8; 8] = b"ldschk01";
const SETTLED: Duration = Duration::from_secs(600);
/// New ones are written this often, or when this many wait.
const EVERY: Duration = Duration::from_secs(5);
const MOST: usize = 512;

fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| !std::env::var("LARP_STORE_CHECK_ONCE").is_ok_and(|v| v.trim() == "0"))
}

/// The names are mixed already.
#[derive(Default)]
struct Plain(u64);

impl Hasher for Plain {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 = self.0.rotate_left(8) ^ u64::from(b);
        }
    }
    fn write_u64(&mut self, v: u64) {
        self.0 = v;
    }
}

pub(super) struct Checked {
    path: PathBuf,
    known: RwLock<HashSet<u64, BuildHasherDefault<Plain>>>,
    fresh: Mutex<(Vec<u64>, Instant)>,
}

/// A record by its place and what its bytes must be.
fn name(offset: u64, len: u32, crc: u32) -> u64 {
    let x = (offset ^ (u64::from(crc) << 32 | u64::from(len))).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    (x ^ offset.rotate_left(29)).wrapping_mul(0xbf58_476d_1ce4_e5b9) ^ x >> 31
}

pub(super) fn path_of(data: &Path) -> PathBuf {
    data.with_extension("chk")
}

impl Checked {
    /// What is known of the segment at `data`; `None` if it is not settled.
    pub(super) fn of(data: &Path) -> Option<Checked> {
        let written = std::fs::metadata(data).ok()?.modified().ok()?;
        (on() && written.elapsed().is_ok_and(|age| age >= SETTLED)).then(|| Checked::open(path_of(data)))
    }

    fn open(path: PathBuf) -> Checked {
        let bytes = std::fs::read(&path).unwrap_or_default();
        let known = match bytes.strip_prefix(MAGIC) {
            // (A torn name at the end is left out, and names none.)
            Some(names) => names.chunks_exact(8).map(|n| u64::from_le_bytes(n.try_into().unwrap_or_default())).collect(),
            None => Default::default(),
        };
        if !bytes.starts_with(MAGIC) || (bytes.len() - MAGIC.len()) % 8 != 0 {
            // Whole again before anything is added to it.
            let known: &HashSet<u64, _> = &known;
            let mut whole = MAGIC.to_vec();
            whole.extend(known.iter().flat_map(|n| n.to_le_bytes()));
            let _ = std::fs::write(&path, whole);
        }
        Checked { path, known: RwLock::new(known), fresh: Mutex::new((Vec::new(), Instant::now())) }
    }

    pub(super) fn has(&self, offset: u64, len: u32, crc: u32) -> bool {
        self.known.read().unwrap_or_else(|e| e.into_inner()).contains(&name(offset, len, crc))
    }

    /// Its bytes were just checked and are right.
    pub(super) fn passed(&self, offset: u64, len: u32, crc: u32) {
        let name = name(offset, len, crc);
        if !self.known.write().unwrap_or_else(|e| e.into_inner()).insert(name) {
            return;
        }
        let mut fresh = self.fresh.lock().unwrap_or_else(|e| e.into_inner());
        fresh.0.push(name);
        if fresh.0.len() >= MOST || fresh.1.elapsed() >= EVERY {
            self.write(&mut fresh);
        }
    }

    fn write(&self, fresh: &mut (Vec<u64>, Instant)) {
        let bytes: Vec<u8> = fresh.0.drain(..).flat_map(u64::to_le_bytes).collect();
        fresh.1 = Instant::now();
        // Not kept is only checked again. (A segment gone since takes its
        // file with it: nothing is made here.)
        if let Ok(mut file) = std::fs::OpenOptions::new().append(true).open(&self.path) {
            let _ = file.write_all(&bytes);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_record_that_passed_is_known_in_the_next_run_and_no_other() {
        let path = std::env::temp_dir().join(format!("larp-checked-{}.chk", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let c = Checked::open(path.clone());
        assert!(!c.has(48, 100, 7));
        c.passed(48, 100, 7);
        c.passed(148, 100, 8);
        assert!(c.has(48, 100, 7));
        let mut fresh = c.fresh.lock().unwrap();
        c.write(&mut fresh);
        drop(fresh);
        // A run killed in the middle of a write.
        std::fs::OpenOptions::new().append(true).open(&path).unwrap().write_all(&[1, 2, 3]).unwrap();
        let c = Checked::open(path.clone());
        assert!(c.has(48, 100, 7) && c.has(148, 100, 8));
        assert!(!c.has(48, 100, 8), "other bytes at the same place are not known");
        assert!(!c.has(48, 101, 7) && !c.has(49, 100, 7));
        assert_eq!(std::fs::metadata(&path).unwrap().len(), 8 + 16, "the torn name is gone");
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn a_segment_written_just_now_is_not_settled() {
        let data = std::env::temp_dir().join(format!("larp-checked-new-{}.dat", std::process::id()));
        std::fs::write(&data, b"x").unwrap();
        assert!(Checked::of(&data).is_none());
        std::fs::remove_file(&data).unwrap();
    }
}
