//! `LARP_AUDIO_REPEATS=1`: how much of the sound the title has decoded was
//! decoded before, with the same decoder state behind it (so that its
//! samples could have been kept). Off by default; for measuring only.

use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use larp_core::sync::{LazyLock, Mutex};

pub(super) const XMA: usize = 0;
pub(super) const OPUS: usize = 1;

pub(super) fn on() -> bool {
    static ON: LazyLock<bool> = LazyLock::new(|| std::env::var("LARP_AUDIO_REPEATS").as_deref().map(str::trim) == Ok("1"));
    *ON
}

/// The key of `data` decoded behind what `before` stands for; use it as the
/// next one's `before` where all history counts, or hash the data alone.
pub(super) fn key(before: u64, data: &[u8]) -> u64 {
    let mut h = DefaultHasher::new();
    before.hash(&mut h);
    data.hash(&mut h);
    h.finish()
}

#[derive(Default)]
struct Seen {
    /// Key → times.
    keys: HashMap<u64, u32>,
    frames: u64,
    again: u64,
    /// Of the last period.
    period: (u64, u64),
    bytes: u64,
}

pub(super) fn note(kind: usize, key: u64, output_bytes: usize) {
    static SEEN: LazyLock<[Mutex<Seen>; 2]> = LazyLock::new(Default::default);
    let mut s = SEEN[kind].lock().unwrap_or_else(|e| e.into_inner());
    let times = s.keys.entry(key).or_insert(0);
    *times += 1;
    let again = *times > 1;
    s.frames += 1;
    s.period.0 += 1;
    if again {
        s.again += 1;
        s.period.1 += 1;
    } else {
        s.bytes += output_bytes as u64;
    }
    if s.period.0 == 8192 {
        tracing::info!(
            kind = ["XMA", "Opus"][kind],
            frames = s.frames,
            again = s.again,
            last_8192_again = s.period.1,
            distinct_mb = s.bytes >> 20,
            "sound decoded again"
        );
        s.period = (0, 0);
    }
}
