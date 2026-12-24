//! `LARP_LIST_SPLIT=<chunks>` (40 if not given; 0: off): a long title list is translated as
//! several recordings, so more than one thread is at it. The frame's last
//! list to finish was one of about 8,000 calls, translated by one thread for
//! 19 ms with no pause while the submission waited for it.
//!
//! The front notes what the title has set ([`Set`]) as it hands chunks over.
//! After so many chunks it closes the recording and begins another, whose
//! stream starts with those sets: a list of ours that goes on where the one
//! before it ended, as the title's own lists do when it splits a pass.
//! Both are named in the title list's place in its submission, in order.
//!
//! Not after a call made outside the stream (it may key what it records by
//! the list of ours), a block of the list's own memory (its state knows its
//! range), or inside a query.

use super::*;
use std::sync::atomic::AtomicU64;

pub(super) static SPLITS: AtomicU64 = AtomicU64::new(0);

/// Chunks a recording takes before it is cut (0: never). Two fast drives each:
/// whole lists 36.7 frames a second, the slowest 5% of frames 37.6 ms, 17% of
/// the time under 30; cut at 40 chunks 37.5, 35.2 ms, 10.8%, at the same CPU
/// cost; at 24 the same again for 2% more of it.
pub(super) fn after_chunks() -> u32 {
    static N: OnceLock<u32> = OnceLock::new();
    *N.get_or_init(|| std::env::var("LARP_LIST_SPLIT").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(40))
}

/// Root parameters kept; a list that sets a higher one is not cut.
const SLOTS: usize = 64;
const VERTEX: usize = 32;

/// What a root parameter holds, but for a table ([`Set::tables`]: a slot
/// remembers its table's fill under a view or constants set over it).
#[derive(Clone, Default, PartialEq, Eq, Debug)]
enum Over {
    #[default]
    None,
    View(u64, u64),
    Constants(Vec<u32>),
}

/// What the title has set in a list so far: the last of each kind.
#[derive(Default, PartialEq, Eq, Debug)]
pub(super) struct Set {
    pipeline: u64,
    quad: Option<u64>,
    /// Whole commands, header and all, of what one call sets whole.
    whole: [Vec<u64>; 8],
    index: [u64; 2],
    vertex: [[u64; 2]; VERTEX],
    vertex_end: usize,
    /// Compute 1, graphics 0: a table's words ([`TABLE`]) by parameter.
    tables: [Vec<Option<[u64; 3]>>; 2],
    over: [Vec<Over>; 2],
    /// Queries begun and not ended.
    queries: u32,
    /// The list has something a cut cannot carry over.
    pub(super) fixed: bool,
}

fn put(out: &mut Vec<u64>, op: u64, args: &[u64]) {
    out.push(op | (args.len() as u64) << 16);
    out.extend_from_slice(args);
}

impl Set {
    pub(super) fn may_cut(&self) -> bool {
        !self.fixed && self.queries == 0
    }

    pub(super) fn clear(&mut self) {
        self.pipeline = 0;
        self.quad = None;
        self.whole.iter_mut().for_each(Vec::clear);
        self.index = [0; 2];
        self.vertex = [[0; 2]; VERTEX];
        self.vertex_end = 0;
        self.tables.iter_mut().for_each(Vec::clear);
        self.over.iter_mut().for_each(Vec::clear);
        self.queries = 0;
        self.fixed = false;
    }

    fn over(&mut self, compute: bool, slot: u32) -> Option<&mut Over> {
        let (list, s) = (&mut self.over[usize::from(compute)], slot as usize);
        if s >= SLOTS {
            self.fixed = true;
            return None;
        }
        if list.len() <= s {
            list.resize(s + 1, Over::None);
        }
        Some(&mut list[s])
    }

    fn constants(&mut self, compute: bool, slot: u32, offset: u32, values: &[u32]) {
        let Some(over) = self.over(compute, slot) else { return };
        if !matches!(over, Over::Constants(_)) {
            *over = Over::Constants(Vec::new());
        }
        if let Over::Constants(c) = over {
            let end = offset as usize + values.len();
            if c.len() < end {
                c.resize(end, 0);
            }
            c[offset as usize..end].copy_from_slice(values);
        }
    }

    fn table(&mut self, compute: bool, slot: u32, w: &[u64]) {
        let Some(over) = self.over(compute, slot) else { return };
        *over = Over::None;
        let (list, s) = (&mut self.tables[usize::from(compute)], slot as usize);
        if list.len() <= s {
            list.resize(s + 1, None);
        }
        // Bound again with no fill: still the table of that fill.
        if w[0] & 2 == 0 && list[s].is_some_and(|had| had[1] == w[1]) {
            return;
        }
        list[s] = Some([w[0], w[1], w[2]]);
    }

    /// Notes what a chunk of the stream sets.
    pub(super) fn note(&mut self, stream: &[u64]) {
        for (op, w) in commands(stream) {
            let whole = match op {
                RESET => {
                    self.pipeline = word(w, 0);
                    continue;
                }
                plain_op::SET_PIPELINE => {
                    self.pipeline = word(w, 0);
                    self.quad = None;
                    continue;
                }
                plain_op::QUAD_MASK => {
                    self.quad = Some(word(w, 0));
                    continue;
                }
                TABLE => {
                    self.table(w[0] & 1 != 0, (w[0] >> 32) as u32, w);
                    continue;
                }
                ROOT_VIEW => {
                    if let Some(over) = self.over(w[0] & 1 != 0, (w[0] >> 32) as u32) {
                        *over = Over::View(w[1], w[2]);
                    }
                    continue;
                }
                plain_op::GRAPHICS_VIEW | plain_op::COMPUTE_VIEW => {
                    if let Some(over) = self.over(op == plain_op::COMPUTE_VIEW, word(w, 0) as u32) {
                        *over = Over::View(word(w, 1), 0);
                    }
                    continue;
                }
                plain_op::GRAPHICS_CONSTANT | plain_op::COMPUTE_CONSTANT => {
                    let compute = op == plain_op::COMPUTE_CONSTANT;
                    self.constants(compute, word(w, 0) as u32, word(w, 2) as u32, &[word(w, 1) as u32]);
                    continue;
                }
                GRAPHICS_CONSTANTS | COMPUTE_CONSTANTS => {
                    let values = at_slice::<u32>(w, 2, w[1] as usize);
                    self.constants(op == COMPUTE_CONSTANTS, w[0] as u32, (w[0] >> 32) as u32, values);
                    continue;
                }
                VERTEX_BUFFERS => {
                    let (start, count) = (w[0] as u32 as usize, (w[0] >> 32) as usize);
                    for i in 0..count.min(VERTEX.saturating_sub(start)) {
                        // (None given: the slots are emptied.)
                        let view = if w[1] == 0 { [0; 2] } else { [word(w, 2 + 2 * i), word(w, 3 + 2 * i)] };
                        self.vertex[start + i] = view;
                        self.vertex_end = self.vertex_end.max(start + i + 1);
                    }
                    continue;
                }
                plain_op::BEGIN_QUERY => {
                    self.queries += 1;
                    continue;
                }
                plain_op::END_QUERY => {
                    // (A timestamp has no beginning.)
                    self.queries = self.queries.saturating_sub(1);
                    continue;
                }
                UPLOAD | RR_EVALUATE => {
                    self.fixed = true;
                    continue;
                }
                HEAPS => 0,
                TARGETS => 1,
                VIEWPORTS => 2,
                SCISSORS => 3,
                plain_op::TOPOLOGY => 4,
                plain_op::STENCIL_REF => 5,
                BLEND_FACTOR => 6,
                plain_op::DEPTH_BOUNDS => 7,
                INDEX_BUFFER => {
                    // Beside the vertex buffers: one view of two words.
                    self.index = if w[0] == 0 { [0; 2] } else { [word(w, 1), word(w, 2)] };
                    continue;
                }
                _ => continue,
            };
            let kept = &mut self.whole[whole];
            kept.clear();
            put(kept, op, w);
        }
    }

    /// The pipeline the next recording is reset with.
    pub(super) fn pipeline(&self) -> This {
        self.pipeline as This
    }

    /// The descriptor heaps set, for the next recording to hold.
    pub(super) fn heaps(&self) -> impl Iterator<Item = This> + '_ {
        let heaps = &self.whole[0];
        heaps.iter().skip(2).map(|&h| h as This)
    }

    /// Writes what is set as commands, behind a `RESET` with [`Self::pipeline`].
    pub(super) fn replay(&self, out: &mut Vec<u64>) {
        for whole in &self.whole {
            out.extend_from_slice(whole);
        }
        if let Some(mask) = self.quad {
            put(out, plain_op::QUAD_MASK, &[mask]);
        }
        if self.index != [0; 2] {
            put(out, INDEX_BUFFER, &[1, self.index[0], self.index[1]]);
        }
        if self.vertex_end != 0 {
            let views = self.vertex[..self.vertex_end].as_flattened();
            out.push(VERTEX_BUFFERS | (2 + views.len() as u64) << 16);
            out.extend_from_slice(&[(self.vertex_end as u64) << 32, 1]);
            out.extend_from_slice(views);
        }
        for compute in [0, 1] {
            for table in self.tables[compute].iter().flatten() {
                put(out, TABLE, table);
            }
            for (slot, over) in self.over[compute].iter().enumerate() {
                let slot = slot as u64;
                match over {
                    Over::None => {}
                    Over::View(address, size) => put(out, ROOT_VIEW, &[compute as u64 | slot << 32, *address, *size]),
                    Over::Constants(c) => {
                        let op = if compute == 1 { COMPUTE_CONSTANTS } else { GRAPHICS_CONSTANTS };
                        out.push(op | (2 + c.len().div_ceil(2) as u64) << 16);
                        out.extend_from_slice(&[slot, c.len() as u64]);
                        out.extend(c.chunks(2).map(|p| u64::from(p[0]) | u64::from(p.get(1).copied().unwrap_or(0)) << 32));
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A stream of sets with some of every kind, from a small generator.
    fn stream(seed: u64, calls: usize) -> Vec<u64> {
        let mut x = seed | 1;
        let mut r = move |n: u64| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x % n
        };
        let mut s = Vec::new();
        put(&mut s, RESET, &[r(5)]);
        for _ in 0..calls {
            let c = r(2);
            match r(15) {
                0 => put(&mut s, plain_op::SET_PIPELINE, &[r(9)]),
                1 => put(&mut s, plain_op::QUAD_MASK, &[r(9)]),
                2 | 3 => put(&mut s, TABLE, &[c | r(2) << 1 | r(8) << 32, r(4) * 64, 7]),
                4 => put(&mut s, ROOT_VIEW, &[c | r(8) << 32, r(99), r(99)]),
                5 => put(&mut s, plain_op::COMPUTE_VIEW, &[r(8), r(99)]),
                6 => put(&mut s, plain_op::GRAPHICS_CONSTANT, &[r(8), r(99), r(6)]),
                7 => put(&mut s, COMPUTE_CONSTANTS, &[r(8) | r(4) << 32, 3, r(99) | r(99) << 32, r(99)]),
                8 => put(&mut s, VERTEX_BUFFERS, &[r(4) | 2 << 32, 1, r(9), r(9), r(9), r(9)]),
                9 => put(&mut s, VERTEX_BUFFERS, &[r(4) | 2 << 32, 0]),
                10 => put(&mut s, INDEX_BUFFER, &[1, 1 + r(9), r(9)]),
                11 => put(&mut s, HEAPS, &[2, 1 + r(9), 1 + r(9)]),
                12 => put(&mut s, VIEWPORTS, &[1, r(9), r(9), r(9)]),
                13 => put(&mut s, plain_op::TOPOLOGY, &[r(9)]),
                _ => put(&mut s, plain_op::DRAW, &[3, 1, 0, 0]),
            }
        }
        s
    }

    #[test]
    fn a_replay_leaves_what_the_whole_stream_leaves() {
        for seed in 1..400u64 {
            let whole = stream(seed * 0x9E37_79B9, 120);
            let mut before = Set::default();
            before.note(&whole);
            let mut again = Vec::new();
            put(&mut again, RESET, &[before.pipeline]);
            before.replay(&mut again);
            let mut after = Set::default();
            after.note(&again);
            // (A slot never set and one past the last set are the same.)
            for c in [0, 1] {
                let n = before.over[c].len().max(after.over[c].len());
                before.over[c].resize(n, Over::None);
                after.over[c].resize(n, Over::None);
                let n = before.tables[c].len().max(after.tables[c].len());
                before.tables[c].resize(n, None);
                after.tables[c].resize(n, None);
            }
            assert_eq!(before, after, "seed {seed}");
        }
    }

    #[test]
    fn a_query_an_upload_and_a_high_slot_keep_the_list_whole() {
        let mut set = Set::default();
        let mut s = Vec::new();
        put(&mut s, plain_op::BEGIN_QUERY, &[1, 0, 0]);
        set.note(&s);
        assert!(!set.may_cut());
        s.clear();
        put(&mut s, plain_op::END_QUERY, &[1, 0, 0]);
        set.note(&s);
        assert!(set.may_cut());
        s.clear();
        put(&mut s, ROOT_VIEW, &[(SLOTS as u64) << 32, 1, 1]);
        set.note(&s);
        assert!(!set.may_cut());
        set.clear();
        assert!(set.may_cut());
        s.clear();
        put(&mut s, UPLOAD, &[0]);
        set.note(&s);
        assert!(!set.may_cut());
    }
}
