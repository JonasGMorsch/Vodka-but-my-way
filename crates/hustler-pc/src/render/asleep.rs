//! Programs for reflections that have had nothing to do for some time are not sent (`LARP_PC_ASLEEP=2`, live; 1: they are only
//! watched; off until it is judged).
//!
//! The light of reflections on water and on what is seen through is worked out by one program for each kind of surface, some 190 for either, with the
//! numbers of groups written by the card: most of the time it writes none. On a console such a dispatch is over at once. AMD's driver for a PC has the
//! program's code fetched for each, 156 KB on the average, whether or not it runs then: 36 MB and 0.55 ms for either stretch, in frames in which 1 and
//! 15 of the 190 had anything to do (12/29/2026, RX 6800; `dispatch_cost.rs`). Who records the frame cannot know which: the rays are traced in it.
//!
//! So the numbers are read back, and a program that had no groups in such a stretch for [`QUIET`] frames is left out of it until it has some again. That is
//! known [`BACK`] frames later. In these frames its surface shows in the reflection what the engine lays under all of them first, the light of the sky
//! (`CS_DeferredFallbacksWater_SkyProbe`, `CS_DeferredFallbacksAlpha_SkyProbe`). How often that came to pass is counted ([`Past::line`]).
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex};

use windows::Win32::Graphics::Direct3D12::*;
use windows::core::Interface;

use super::live::Live;

static SET: Live = Live::new("LARP_PC_ASLEEP");
/// `CS_GenerateShaderBins_Tiled`: sorts the rays of a reflection by the programs of what they hit. Those come right behind it.
const BINS: u64 = 0xf41a_fb81_0c1e_29c6;
/// The numbers of one stretch lie in two tables, each within so many bytes; stretches on their way; frames until their numbers are there.
const BYTES: u64 = 16 << 10;
const TABLES: usize = 2;
const SLOTS: usize = 32;
const BACK: u64 = 3;
/// Frames without a group before a program sleeps, and how old what is known of a stretch may be.
const QUIET: u64 = 120;
const FRESH: u64 = 20;

pub(super) fn on() -> bool {
    SET.get().is_some_and(|v| v != 0)
}

/// What a recorder knows of the stretch it is in.
#[derive(Default)]
pub(super) struct Stretch {
    /// The last programs in front of it: they say which one it is.
    trail: [u64; 3],
    open: Option<Open>,
}

struct Open {
    which: u64,
    sleeping: Arc<HashSet<u64>>,
    /// A buffer each, and from where to where.
    tables: Vec<(usize, u64, u64)>,
    /// Each of its dispatches: the program, the table and where in the buffer its numbers lie, and whether it was left out.
    rows: Vec<Row>,
}

type Row = (u64, usize, u64, bool);

impl Stretch {
    pub(super) fn is_open(&self) -> bool {
        self.open.is_some()
    }

    /// Whether something of it was there already: what waits then does not belong to it.
    pub(super) fn began(&self) -> bool {
        self.open.as_ref().is_some_and(|o| !o.rows.is_empty())
    }

    /// A dispatch of `program` comes, with its numbers in `place` (a buffer and where in it) if the card writes them. Whether it belongs to the stretch,
    /// and is to be left out.
    pub(super) fn takes(&mut self, program: u64, place: Option<(usize, u64)>) -> Option<bool> {
        let (open, (buffer, at)) = (self.open.as_mut()?, place?);
        let wider = |t: &(usize, u64, u64)| (t.1.min(at), t.2.max(at + 12));
        let table = match open.tables.iter().position(|t| t.0 == buffer && wider(t).1 - wider(t).0 <= BYTES) {
            Some(n) => n,
            None if open.tables.len() < TABLES => {
                open.tables.push((buffer, at, at + 12));
                open.tables.len() - 1
            }
            None => return None,
        };
        (open.tables[table].1, open.tables[table].2) = wider(&open.tables[table]);
        let left_out = open.sleeping.contains(&program) && SET.get() != Some(1);
        open.rows.push((program, table, at, left_out));
        Some(left_out)
    }

    /// A dispatch that belongs to none was recorded.
    pub(super) fn passes(&mut self, program: u64, past: &Past, now: u64) {
        if program == BINS {
            let which = self.trail.iter().fold(0u64, |h, p| (h ^ p).wrapping_mul(0x100_0000_01b3).rotate_left(23));
            self.open = Some(Open { which, sleeping: past.sleeping(which, now), tables: Vec::new(), rows: Vec::new() });
        }
        self.trail.rotate_left(1);
        self.trail[2] = program;
    }
}

/// What is known of one stretch.
#[derive(Default)]
struct Known {
    first: u64,
    last: u64,
    /// By program: since when it is known, and when it had groups last (0: never).
    programs: HashMap<u64, (u64, u64)>,
}

impl Known {
    fn read(&mut self, frame: u64, groups: impl Iterator<Item = (u64, u64)>) {
        if self.first == 0 || self.last + FRESH < frame {
            // (Nobody looked for a while: from the beginning.)
            *self = Known { first: frame, ..Default::default() };
        }
        self.last = self.last.max(frame);
        for (program, many) in groups {
            let known = self.programs.entry(program).or_insert((frame, 0));
            if many != 0 {
                known.1 = known.1.max(frame);
            }
        }
    }

    fn sleeping(&self, now: u64) -> HashSet<u64> {
        if self.last + FRESH < now {
            return HashSet::new();
        }
        self.programs.iter().filter(|(_, (since, last))| (*since).max(*last) + QUIET <= self.last).map(|(&p, _)| p).collect()
    }
}

struct Slot {
    frame: u64,
    which: u64,
    from: [u64; TABLES],
    rows: Vec<Row>,
}

pub(super) struct Past {
    known: Mutex<HashMap<u64, Known>>,
    slots: Mutex<Vec<Option<Slot>>>,
    back: ID3D12Resource,
    mapped: usize,
    /// Dispatches of such stretches that were sent, those left out; how many of these would have had groups, and how many groups; stretches with no room.
    counts: [AtomicU64; 5],
}

impl Past {
    pub(super) fn new(device: &ID3D12Device) -> Result<Past, String> {
        let heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_READBACK, ..Default::default() };
        let desc = super::space::buffer_desc((SLOTS * TABLES) as u64 * BYTES, D3D12_RESOURCE_FLAG_NONE);
        let mut back: Option<ID3D12Resource> = None;
        let mut mapped = std::ptr::null_mut();
        // SAFETY: a plain creation; the memory stays mapped as long as the buffer is there.
        unsafe {
            device.CreateCommittedResource(&heap, D3D12_HEAP_FLAG_NONE, &desc, D3D12_RESOURCE_STATE_COPY_DEST, None, &mut back).map_err(crate::d3d::err("memory for numbers of groups"))?;
            back.as_ref().unwrap().Map(0, None, Some(&mut mapped)).map_err(crate::d3d::err("memory for numbers of groups"))?;
        }
        Ok(Past {
            known: Mutex::default(),
            slots: Mutex::new((0..SLOTS).map(|_| None).collect()),
            back: back.unwrap(),
            mapped: mapped as usize,
            counts: [const { AtomicU64::new(0) }; 5],
        })
    }

    fn count(&self, n: usize, by: u64) {
        self.counts[n].fetch_add(by, Relaxed);
    }

    /// The programs that sleep in a stretch, by all that has come back.
    fn sleeping(&self, which: u64, now: u64) -> Arc<HashSet<u64>> {
        let mut slots = self.slots.lock().unwrap_or_else(|e| e.into_inner());
        let mut known = self.known.lock().unwrap_or_else(|e| e.into_inner());
        for (n, slot) in slots.iter_mut().enumerate() {
            let Some(s) = slot.take_if(|s| s.frame + BACK <= now) else { continue };
            let groups: Vec<(u64, u64)> = s
                .rows
                .iter()
                .map(|&(program, table, at, left_out)| {
                    // SAFETY: within the slot, as it was filled.
                    let [x, y, z] = unsafe { ((self.mapped + (n * TABLES + table) * BYTES as usize + (at - s.from[table]) as usize) as *const [u32; 3]).read_unaligned() };
                    let many = u64::from(x) * u64::from(y) * u64::from(z);
                    if left_out && many != 0 {
                        self.count(2, 1);
                        self.count(3, many);
                    }
                    (program, many)
                })
                .collect();
            known.entry(s.which).or_default().read(s.frame, groups.into_iter());
        }
        Arc::new(known.get(&which).map(|k| k.sleeping(now)).unwrap_or_default())
    }

    /// The stretch is over: the card writes its numbers down.
    ///
    /// # Safety
    /// A list that is being recorded, in which whoever wrote the numbers is waited for; their buffer is there.
    pub(super) unsafe fn keep(&self, list: &ID3D12GraphicsCommandList7, stretch: &mut Stretch, now: u64) {
        let Some(open) = stretch.open.take().filter(|o| !o.rows.is_empty()) else { return };
        let out = open.rows.iter().filter(|r| r.3).count() as u64;
        self.count(0, open.rows.len() as u64 - out);
        self.count(1, out);
        let mut slots = self.slots.lock().unwrap_or_else(|e| e.into_inner());
        let Some(n) = slots.iter().position(Option::is_none) else {
            self.count(4, 1);
            return;
        };
        let mut from = [0; TABLES];
        for (t, &(buffer, first, end)) in open.tables.iter().enumerate() {
            from[t] = first;
            // SAFETY: the caller's; within both.
            unsafe {
                let buffer = buffer as *mut std::ffi::c_void;
                let Some(buffer) = ID3D12Resource::from_raw_borrowed(&buffer) else { return };
                list.CopyBufferRegion(&self.back, (n * TABLES + t) as u64 * BYTES, buffer, first, end - first);
            }
        }
        slots[n] = Some(Slot { frame: now, which: open.which, from, rows: open.rows });
    }

    pub(super) fn line(&self) -> String {
        let [sent, out, missed, groups, room] = [0, 1, 2, 3, 4].map(|n| self.counts[n].load(Relaxed));
        if sent + out == 0 {
            return String::new();
        }
        let known = self.known.lock().unwrap_or_else(|e| e.into_inner());
        let each: Vec<String> = known.iter().map(|(which, k)| format!("{:04x}: {} of {} asleep", which & 0xffff, k.sleeping(k.last).len(), k.programs.len())).collect();
        format!("reflections' programs: {sent} sent, {out} left out, {missed} of these would have had groups ({groups} in all); {room} stretches not read back; {}", each.join(", "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn who_has_nothing_to_do_for_long_sleeps_until_it_has() {
        let mut k = Known::default();
        for frame in 1..=QUIET {
            k.read(frame, [(1, 0), (2, 5), (3, u64::from(frame == 50))].into_iter());
            assert!(k.sleeping(frame + 3).is_empty());
        }
        k.read(QUIET + 1, [(1, 0), (2, 5), (3, 0)].into_iter());
        assert_eq!(k.sleeping(QUIET + 4), HashSet::from([1]));
        for frame in QUIET + 2..QUIET + 60 {
            k.read(frame, [(1, 0), (2, 5), (3, 0), (4, 0)].into_iter());
        }
        assert_eq!(k.sleeping(QUIET + 60), HashSet::from([1, 3]), "a new one is looked at for as long as any");
        k.read(QUIET + 60, [(1, 2), (2, 5), (3, 0), (4, 0)].into_iter());
        assert_eq!(k.sleeping(QUIET + 63), HashSet::from([3]), "at once when it has some");
        assert!(k.sleeping(QUIET + 61 + FRESH).is_empty(), "nothing is known any more");
        k.read(QUIET + 200, [(1, 0), (3, 0)].into_iter());
        assert!(k.sleeping(QUIET + 201).is_empty());
    }

    #[test]
    fn a_stretch_is_what_has_its_numbers_together_behind_the_sorting() {
        let mut s = Stretch::default();
        assert_eq!(s.takes(7, Some((1, 0))), None);
        s.open = Some(Open { which: 0, sleeping: Arc::new(HashSet::from([7])), tables: Vec::new(), rows: Vec::new() });
        assert!(!s.began());
        assert_eq!(s.takes(7, Some((1, 4096))), Some(true));
        assert_eq!(s.takes(8, Some((1, 4096 + 320))), Some(false));
        assert_eq!(s.takes(9, None), None, "with numbers of its own");
        assert_eq!(s.takes(8, Some((1, 1 << 20))), Some(false), "its other table");
        assert_eq!(s.takes(7, Some((1, (1 << 20) - 96))), Some(true));
        assert_eq!(s.takes(7, Some((2, 4096))), None, "another buffer");
        assert_eq!(s.takes(7, Some((1, 4096 + BYTES))), None, "far away");
        let open = s.open.as_ref().unwrap();
        assert!(s.began());
        assert_eq!(open.rows, [(7, 0, 4096, true), (8, 0, 4416, false), (8, 1, 1 << 20, false), (7, 1, (1 << 20) - 96, true)]);
        assert_eq!(open.tables, [(1, 4096, 4428), (1, (1 << 20) - 96, (1 << 20) + 12)]);
    }
}
