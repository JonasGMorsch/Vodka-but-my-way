//! XMA frames decoded before are not decoded again.
//!
//! The title plays few distinct sounds over and over: on the fast drive 94%
//! of a million frames had been decoded before, 61 MB of samples in all
//! (12/23, `LARP_AUDIO_REPEATS=1`). What a frame decodes to depends on the
//! frame and, through the overlap of the transform, on the one before it,
//! and on nothing further back: both frames' hashes are the key. (A frame
//! may in theory use scale factors it did not bring, of any frame before:
//! [`xma::Decoder::leaned_on_past`]; it is then not kept.)
//!
//! `LARP_XMA_CACHE_MB` is the most kept (default 192, 0 = off);
//! `LARP_XMA_CACHE_VERIFY=1` decodes every frame anyway and compares.

use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use larp_core::sync::{LazyLock, Mutex};

use larp_formats::xma;

/// Hash of a frame, 16 bytes of BLAKE3; zeros stand for "no frame before".
type Id = [u8; 16];

/// The keys are hashes already.
#[derive(Default)]
struct First8(u64);

impl Hasher for First8 {
    fn write(&mut self, bytes: &[u8]) {
        for part in bytes.chunks_exact(8) {
            self.0 = self.0.rotate_left(21) ^ u64::from_le_bytes(part.try_into().unwrap());
        }
    }
    fn write_usize(&mut self, _: usize) {}
    fn finish(&self) -> u64 {
        self.0
    }
}

type Frames = HashMap<[Id; 2], Box<[i16]>, BuildHasherDefault<First8>>;

/// What was used lately, and what was before that: once `new` holds half
/// the room, `old` is dropped and takes its place.
#[derive(Default)]
struct Cache {
    new: Frames,
    new_bytes: usize,
    old: Frames,
}

/// Samples and an entry's own size.
fn size(pcm: &[i16]) -> usize {
    size_of_val(pcm) + 64
}

impl Cache {
    /// Appends the samples kept under `key` to `out`; whether there were any.
    fn get(&mut self, key: &[Id; 2], out: &mut Vec<i16>, room: usize) -> bool {
        if let Some(pcm) = self.new.get(key) {
            out.extend_from_slice(pcm);
            return true;
        }
        let Some(pcm) = self.old.remove(key) else { return false };
        out.extend_from_slice(&pcm);
        self.put(*key, pcm, room);
        true
    }

    fn put(&mut self, key: [Id; 2], pcm: Box<[i16]>, room: usize) {
        if self.new_bytes + size(&pcm) > room / 2 {
            self.old = std::mem::take(&mut self.new);
            self.new_bytes = 0;
        }
        self.new_bytes += size(&pcm);
        if let Some(was) = self.new.insert(key, pcm) {
            self.new_bytes -= size(&was);
        }
    }
}

static CACHE: LazyLock<Mutex<Cache>> = LazyLock::new(Default::default);

fn room() -> usize {
    static ROOM: LazyLock<usize> = LazyLock::new(|| {
        std::env::var("LARP_XMA_CACHE_MB").ok().and_then(|v| v.trim().parse::<usize>().ok()).unwrap_or(192).min(4096) << 20
    });
    *ROOM
}

fn verify() -> bool {
    static ON: LazyLock<bool> =
        LazyLock::new(|| std::env::var("LARP_XMA_CACHE_VERIFY").as_deref().map(str::trim) == Ok("1"));
    *ON
}

/// [`xma::Decoder`], with the frames of every voice kept.
pub(super) struct Decoder {
    inner: xma::Decoder,
    /// The format, part of each frame's hash.
    format: [u8; 8],
    room: usize,
    verify: bool,
    before: Id,
    /// The last frame, where its samples came from the cache: `inner` has
    /// not seen it, and must before it can go on from it.
    unseen: Option<(Vec<u8>, usize)>,
    spare: Vec<u8>,
}

impl Decoder {
    pub(super) fn new(channels: usize, rate: u32) -> Self {
        Self::with(channels, rate, room(), verify())
    }

    fn with(channels: usize, rate: u32, room: usize, verify: bool) -> Self {
        let mut format = [0; 8];
        format[..4].copy_from_slice(&(channels as u32).to_le_bytes());
        format[4..].copy_from_slice(&rate.to_le_bytes());
        Self {
            inner: xma::Decoder::new(channels, rate),
            format,
            room,
            verify,
            before: Id::default(),
            unseen: None,
            spare: Vec::new(),
        }
    }

    pub(super) fn channels(&self) -> usize {
        self.inner.channels()
    }

    fn catch_up(&mut self) {
        if let Some((data, bits)) = self.unseen.take() {
            // Its samples are played already; only what overlaps the next frame is wanted.
            let mut played = Vec::new();
            let _ = self.inner.decode(&data, bits, &mut played);
            self.spare = data;
        }
    }

    /// As [`xma::Decoder::decode`].
    pub(super) fn decode(&mut self, data: &[u8], bits: usize, out: &mut Vec<i16>) -> Result<(), xma::Error> {
        if self.room == 0 {
            return self.inner.decode(data, bits, out);
        }
        let mut hash = blake3::Hasher::new();
        hash.update(&self.format);
        hash.update(&(bits as u64).to_le_bytes());
        hash.update(data);
        let id: Id = hash.finalize().as_bytes()[..16].try_into().unwrap();
        let key = [std::mem::replace(&mut self.before, id), id];
        let start = out.len();
        let kept = CACHE.lock().unwrap_or_else(|e| e.into_inner()).get(&key, out, self.room);
        count(kept);
        if kept && !self.verify {
            let mut copy = self.unseen.take().map_or_else(|| std::mem::take(&mut self.spare), |(data, _)| data);
            copy.clear();
            copy.extend_from_slice(data);
            self.unseen = Some((copy, bits));
            return Ok(());
        }
        self.catch_up();
        let end = out.len();
        let result = self.inner.decode(data, bits, out);
        if kept {
            let same = out[start..end] == out[end..];
            out.truncate(end);
            compared(same && result.is_ok());
        } else if result.is_ok() && !self.inner.leaned_on_past() {
            let pcm = out[start..].into();
            CACHE.lock().unwrap_or_else(|e| e.into_inner()).put(key, pcm, self.room);
        } else {
            // Nor is what follows it known by this frame alone: a key nothing else has.
            static BAD: AtomicU64 = AtomicU64::new(1);
            self.before = [0; 16];
            self.before[8..].copy_from_slice(&BAD.fetch_add(1, Relaxed).to_le_bytes());
        }
        result
    }

    /// As [`xma::Decoder::flush`].
    pub(super) fn flush(&mut self, out: &mut Vec<i16>) {
        self.catch_up();
        self.inner.flush(out);
        self.before = Id::default();
    }
}

fn count(kept: bool) {
    static FRAMES: AtomicU64 = AtomicU64::new(0);
    static KEPT: AtomicU64 = AtomicU64::new(0);
    let kept = KEPT.fetch_add(u64::from(kept), Relaxed) + u64::from(kept);
    let frames = FRAMES.fetch_add(1, Relaxed) + 1;
    if frames.is_multiple_of(1 << 18) {
        let cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
        tracing::info!(frames, kept, mb = cache.new_bytes >> 20, old = cache.old.len(), "XMA frames not decoded again");
    }
}

fn compared(same: bool) {
    static SAME: AtomicU64 = AtomicU64::new(0);
    static OTHER: AtomicU64 = AtomicU64::new(0);
    let count = if same { &SAME } else { &OTHER };
    let n = count.fetch_add(1, Relaxed) + 1;
    if !same && n <= 20 || n.is_multiple_of(1 << 18) {
        tracing::info!(same = SAME.load(Relaxed), other = OTHER.load(Relaxed), "XMA cache compared with decoding");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Bits of any kind: what of them decodes is as good as a real frame.
    fn frames(n: usize, seed: &mut u64) -> Vec<(Vec<u8>, usize)> {
        (0..n)
            .map(|_| {
                let mut byte = || {
                    *seed = seed.wrapping_mul(0x5851_f42d_4c95_7f2d).wrapping_add(0x1405_7b7e_f767_814f);
                    (*seed >> 33) as u8
                };
                let len = 40 + byte() as usize;
                let mut data: Vec<u8> = (0..len).map(|_| byte()).collect();
                // The frame's length in its first 15 bits.
                let bits = len * 8;
                data[0] = (bits >> 7) as u8;
                data[1] = (bits << 1) as u8 | data[1] & 1;
                (data, bits)
            })
            .collect()
    }

    #[test]
    fn cached_voices_sound_as_decoded_ones() {
        let mut seed = 7;
        let all = frames(4000, &mut seed);
        let mut plain = xma::Decoder::new(2, 48_000);
        let good: Vec<_> = all.into_iter().filter(|(d, b)| plain.decode(d, *b, &mut Vec::new()).is_ok() && !plain.leaned_on_past()).collect();
        println!("{} frames decode", good.len());
        assert!(good.len() >= 8);
        let good = &good[..good.len().min(40)];
        let bad = frames(4, &mut seed);
        for room in [192 << 20, 40_000] {
            let mut ours: Vec<_> = (0..4).map(|i| (Decoder::with(1 + i % 2, 48_000, room, false), xma::Decoder::new(1 + i % 2, 48_000), 0)).collect();
            for step in 0..20_000usize {
                seed = seed.wrapping_mul(0x5851_f42d_4c95_7f2d).wrapping_add(0x1405_7b7e_f767_814f);
                let pick = (seed >> 40) as usize;
                let voice = pick % ours.len();
                let (a, b, at) = &mut ours[voice];
                let (mut x, mut y) = (vec![5i16; 3], vec![5i16; 3]);
                match pick >> 8 & 63 {
                    0 => {
                        a.flush(&mut x);
                        b.flush(&mut y);
                    }
                    1 => {
                        let (d, n) = &bad[pick % bad.len()];
                        assert_eq!(a.decode(d, *n, &mut x).is_ok(), b.decode(d, *n, &mut y).is_ok());
                    }
                    2 => *at = pick >> 16,
                    _ => {}
                }
                let (d, n) = &good[*at % good.len()];
                *at += 1;
                assert_eq!(a.decode(d, *n, &mut x).is_ok(), b.decode(d, *n, &mut y).is_ok());
                assert_eq!(x, y, "room {room}, step {step}, voice {voice}");
            }
        }
    }
}
