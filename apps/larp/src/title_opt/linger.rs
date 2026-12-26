//! What the title stops using stays loaded for some seconds while memory is
//! plentiful.
//!
//! The title's streaming goes through its loaded objects once a frame and asks
//! `258be00(manager, object, work)` of each whether to keep it. One nobody uses
//! or refers to is let go in the same frame, whatever memory is free: in a
//! night street the same cars were read, unpacked, made and dropped every
//! 0.41 s, more than half of all that was streamed, with 3 of the pool's 6 GB
//! never used.
//!
//! Here such an object is answered "keep" until it has gone unused for
//! `LARP_LINGER_S` seconds (8 by default, 0 off). The title asks again every
//! frame, so nothing is owed to it: wanted again it is simply still there, and
//! its own answer stands when the time is over. The time shrinks to nothing as
//! the streaming pool or the card fills ([`larp_gpu::pager::spare`]).
//!
//! Only of the kinds in `LARP_LINGER_KINDS` (5 and 29 by default: what came
//! back most, 54% and 64% of it within 20 s). Not all kinds may: with every one
//! kept while a world loaded, a list of the title's of fixed length ran out
//! (int3 at `5248f91`), and the title ended.

use std::sync::atomic::{AtomicU32, AtomicU64, AtomicUsize, Ordering::Relaxed};

use larp_core::sync::Mutex;

/// `push r15; push r14; push r13`.
const KEEP: usize = 0x258_BE00;
const KEEP_ENTRY: [u8; 6] = [0x41, 0x57, 0x41, 0x56, 0x41, 0x55];
type Keep = unsafe extern "system" fn(usize, *const u8, usize) -> u32;
static ORIGINAL: AtomicUsize = AtomicUsize::new(0);

/// An object's state that says it is loaded (bits 5 to 8 of its word at 0x1A).
const LOADED: u16 = 5;
/// Not asked of for this long, an object was wanted in between: anew.
const GAP_MS: u32 = 400;
/// How long the title's own answer on a lingering object stands for ours: its
/// question goes through all that may refer to the object.
const ASK_MS: u32 = 250;

/// The longest an object lingers, in ms, and what of it applies now.
static MOST_MS: AtomicU32 = AtomicU32::new(0);
static NOW_MS: AtomicU32 = AtomicU32::new(0);
static LOOKED: AtomicU64 = AtomicU64::new(0);
/// Objects first kept, wanted again, and let go at the end of their time.
static COUNTS: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];

/// The kinds of objects that may linger; a bit a kind.
static KINDS: AtomicU64 = AtomicU64::new(0);
/// For each kind: objects first kept, or that would be, and ones asked of anew within 20 s.
static BY_KIND: [[AtomicU64; 2]; 64] = [const { [const { AtomicU64::new(0) }; 2] }; 64];
/// When an object was last let go, by its id (a guess where two share a place).
static GONE: [AtomicU64; 1 << 16] = [const { AtomicU64::new(0) }; 1 << 16];

/// Counts an object let go at `now`; one of 20 s ago or less came back.
fn let_go(id: u32, kind: usize, now: u32) {
    if !said() {
        return;
    }
    let place = &GONE[(id.wrapping_mul(0x9E37_79B1) >> 16) as usize];
    let before = place.swap(u64::from(id) << 32 | u64::from(now), Relaxed);
    if before != 0 && (before >> 32) as u32 == id && now.wrapping_sub(before as u32) < 60 {
        return; // Still the same letting go: a removal takes a frame or two.
    }
    BY_KIND[kind & 63][0].fetch_add(1, Relaxed);
    if before != 0 && (before >> 32) as u32 == id && now.wrapping_sub(before as u32) < 20_000 {
        BY_KIND[kind & 63][1].fetch_add(1, Relaxed);
    }
}

/// The title's name for a kind: the first text its module's fields point to.
fn kind_name(base: usize, kind: usize) -> String {
    // SAFETY: `4e4f4e0(kind)` returns the kind's module, a live object of the title's.
    let module = unsafe { std::mem::transmute::<usize, extern "system" fn(u32) -> usize>(base + 0x4E4_F4E0)(kind as u32) };
    let mut said = Vec::new();
    for at in (8..0x100).step_by(8) {
        let mut p = [0u8; 8];
        let mut text = [0u8; 24];
        if module == 0 || !larp_gpu::pager::try_read(module + at, &mut p) || !larp_gpu::pager::try_read(usize::from_le_bytes(p), &mut text) {
            continue;
        }
        let n = text.iter().position(|&c| c == 0).unwrap_or(24);
        if n >= 3 && text[..n].iter().all(|c| c.is_ascii_graphic() || *c == b' ') {
            said.push(format!("{at:x}:{}", String::from_utf8_lossy(&text[..n])));
        }
    }
    said.join(" ")
}

#[derive(Clone, Copy)]
struct Unused {
    id: u32,
    since: u32,
    last: u32,
    /// When the title's own answer was last taken.
    asked: u32,
}

/// The unused objects by the low bits of their id: some hundreds at a time, so
/// most places are empty.
static UNUSED: [Mutex<Vec<Unused>>; PLACES] = [const { Mutex::new(Vec::new()) }; PLACES];
const PLACES: usize = 8192;
/// How many each of them holds: most hold none, and then nothing is locked.
static HELD: [AtomicU32; PLACES] = [const { AtomicU32::new(0) }; PLACES];

/// Whether `id` lingers without the title being asked at `now`.
fn still(list: &mut [Unused], id: u32, now: u32, most: u32) -> bool {
    list.iter_mut().find(|u| u.id == id).is_some_and(|u| {
        let still = now.wrapping_sub(u.asked) < ASK_MS && now.wrapping_sub(u.last) <= GAP_MS && now.wrapping_sub(u.since) < most;
        if still {
            u.last = now;
        }
        still
    })
}

/// Whether the object `id`, unused at `now`, lingers on: not yet unused for `most` ms.
fn lingers(list: &mut Vec<Unused>, id: u32, now: u32, most: u32) -> bool {
    let mut i = 0;
    let mut found = None;
    while i < list.len() {
        let u = &mut list[i];
        if now.wrapping_sub(u.last) > GAP_MS {
            // Wanted again, or gone another way.
            COUNTS[1].fetch_add(1, Relaxed);
            list.swap_remove(i);
            continue;
        }
        if u.id == id {
            u.last = now;
            u.asked = now;
            found = Some(i);
        }
        i += 1;
    }
    let since = match found {
        Some(i) => list[i].since,
        None if most == 0 => return false,
        None => {
            COUNTS[0].fetch_add(1, Relaxed);
            list.push(Unused { id, since: now, last: now, asked: now });
            now
        }
    };
    if now.wrapping_sub(since) < most {
        return true;
    }
    COUNTS[2].fetch_add(1, Relaxed);
    list.retain(|u| u.id != id);
    false
}

/// Ms since the first asking, from a second on: 0 is never "looked".
fn clock() -> u64 {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    START.get_or_init(std::time::Instant::now).elapsed().as_millis() as u64 + 1000
}

/// What of the time applies, looked up ten times a second.
fn most(now: u64) -> u32 {
    let looked = LOOKED.load(Relaxed);
    if now >= looked + 100 && LOOKED.compare_exchange(looked, now, Relaxed, Relaxed).is_ok() {
        NOW_MS.store((f64::from(MOST_MS.load(Relaxed)) * larp_gpu::pager::spare()) as u32, Relaxed);
        static SAID: AtomicU64 = AtomicU64::new(0);
        if said() && now >= SAID.load(Relaxed) + 10_000 {
            SAID.store(now, Relaxed);
            let [kept, again, over] = [0, 1, 2].map(|i| COUNTS[i].swap(0, Relaxed));
            let base = super::TITLE_BASE.load(Relaxed);
            for (kind, c) in BY_KIND.iter().enumerate() {
                let [gone, back] = [c[0].swap(0, Relaxed), c[1].swap(0, Relaxed)];
                if gone != 0 {
                    tracing::info!(kind, gone, back, name = kind_name(base, kind), "linger: kind");
                }
            }
            tracing::info!(kept, again, over, now_ms = NOW_MS.load(Relaxed), "linger: objects the title stopped using, last 10 s");
        }
    }
    NOW_MS.load(Relaxed)
}

unsafe extern "system" fn keep(manager: usize, object: *const u8, work: usize) -> u32 {
    // SAFETY: the title's object, its id at 0, its kind at 0x16 and its state's word at 0x1A.
    let (id, kind, state) = unsafe { (object.cast::<u32>().read(), object.add(0x16).read(), object.add(0x1A).cast::<u16>().read()) };
    let ours = state >> 5 & 0xF == LOADED && KINDS.load(Relaxed) >> (kind & 63) & 1 != 0;
    let bucket = id as usize % PLACES;
    let held = ours && HELD[bucket].load(Relaxed) != 0;
    if held {
        let now = clock();
        let most = most(now);
        if still(&mut UNUSED[bucket].lock().unwrap_or_else(|e| e.into_inner()), id, now as u32, most) {
            return 1;
        }
    }
    // SAFETY: set before the detour could be reached; the caller's arguments.
    let answer = unsafe { std::mem::transmute::<usize, Keep>(ORIGINAL.load(Relaxed))(manager, object, work) };
    if answer & 0xFF != 0 {
        if held {
            // Used again: its time starts anew with the next letting go.
            let mut list = UNUSED[bucket].lock().unwrap_or_else(|e| e.into_inner());
            if let Some(i) = list.iter().position(|u| u.id == id) {
                list.swap_remove(i);
                COUNTS[1].fetch_add(1, Relaxed);
                HELD[bucket].store(list.len() as u32, Relaxed);
            }
        }
        return answer;
    }
    if state >> 5 & 0xF != LOADED {
        return answer;
    }
    let now = clock();
    if !ours {
        let_go(id, usize::from(kind), now as u32);
        return answer;
    }
    let most = most(now);
    let mut list = UNUSED[bucket].lock().unwrap_or_else(|e| e.into_inner());
    let stays = lingers(&mut list, id, now as u32, most);
    HELD[bucket].store(list.len() as u32, Relaxed);
    if stays {
        1
    } else {
        let_go(id, usize::from(kind), now as u32);
        answer
    }
}

fn asked() -> Option<u32> {
    let s = std::env::var("LARP_LINGER_S").ok().and_then(|s| s.trim().parse::<f32>().ok()).unwrap_or(8.0);
    (0.1..=120.0).contains(&s).then(|| (s * 1000.0) as u32)
}

/// The counts by kind, said only beside the log of what is read.
fn said() -> bool {
    static SAID: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *SAID.get_or_init(|| std::env::var_os("LARP_READ_LOG").is_some())
}

pub(super) fn wanted() -> bool {
    asked().is_some()
}

pub(super) fn install(base: usize) {
    let Some(most) = asked() else { return };
    MOST_MS.store(most, Relaxed);
    let kinds = std::env::var("LARP_LINGER_KINDS").unwrap_or_else(|_| "5,29".into());
    KINDS.store(kinds.split(',').filter_map(|k| k.trim().parse::<u32>().ok()).filter(|k| *k < 64).fold(0, |m, k| m | 1 << k), Relaxed);
    // SAFETY: the image the offsets are for, mapped, before the title runs;
    // three whole instructions, compared first; the hook has the function's signature.
    match unsafe { larp_loader::detour(base + KEEP, &KEEP_ENTRY, &[], keep as *const () as usize, &ORIGINAL) } {
        Ok(()) => tracing::info!(most_ms = most, "linger: what the title stops using stays loaded for a while (LARP_LINGER_S)"),
        Err(e) => tracing::warn!("linger: not placed: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unused_object_stays_for_its_time_and_one_wanted_again_starts_anew() {
        let mut l = Vec::new();
        for t in (0..3000).step_by(30) {
            assert!(lingers(&mut l, 7, t, 3000));
        }
        assert!(!lingers(&mut l, 7, 3000, 3000));
        assert!(l.is_empty());
        // Used for a while: its time starts again.
        assert!(lingers(&mut l, 7, 3030, 1000));
        assert!(lingers(&mut l, 7, 3800, 1000));
        assert_eq!(l.len(), 1);
        assert!(lingers(&mut l, 7, 4100, 1000));
        assert_eq!((l[0].since, l[0].last), (3800, 4100));
        // The title is asked again only after a while, or when the time is over.
        assert!(still(&mut l, 7, 4100 + ASK_MS - 1, 1000));
        assert!(!still(&mut l, 7, 4100 + ASK_MS, 1000));
        assert!(!still(&mut l, 7, 4200, 300));
        assert!(!still(&mut l, 8, 4100, 1000));
        l[0].last = 4100;
        // Another beside it; memory short: neither stays.
        assert!(lingers(&mut l, 519, 4110, 1000));
        assert!(!lingers(&mut l, 7, 4120, 0));
        assert!(!lingers(&mut l, 519, 4120, 0));
        assert!(!lingers(&mut l, 8, 4120, 0));
        assert!(l.is_empty());
        // Across the clock's turn.
        assert!(lingers(&mut l, 9, u32::MAX - 10, 100));
        assert!(lingers(&mut l, 9, 50, 100));
        assert!(!lingers(&mut l, 9, 95, 100));
    }
}
