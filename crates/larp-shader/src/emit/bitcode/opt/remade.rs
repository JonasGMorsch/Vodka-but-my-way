//! Values made once more where they are read again far below, so that no register holds them
//! in between.
//!
//! A long compute program reads its pixel's place at its beginning and at its end. The place,
//! the place in its tile and the tile's corner are eight values made of two, each with a step or
//! three, and the driver holds all eight over the 45,000 instructions between: it makes no
//! value of a program twice but constants. In `CS_IrradianceCache_Shade` (a53a7977fe762268), the
//! costliest compute program of the direct renderer on an RX 6800, they are the difference
//! between 168 registers and 160: five waves in flight or six.
//!
//! [`Module::sink_and_rematerialize`] makes a value again only when all it is made of is held
//! there anyway, one value at a time: here none is. This pass takes together the values that are
//! read again behind one block, follows each down to what is held there anyway or cannot be made
//! again, and makes them all if that holds fewer values than it frees.
//!
//! The driver finds a step that is made twice and makes it once. So what a value is made of here
//! goes through a sum with a nought the driver cannot see: `x * (x + 1) & 1` of a scalar `x`.
//!
//! Exact: integer steps, moves of bits and single sums of floats, whose operands come out of
//! those moves with every bit as it was, each the same in every lane that gets there.

use std::collections::{BTreeMap, HashSet};

use super::{Bin, Cast, FxHashMap, Inst, Module, Op, Term, Tree, Ty, TypeDef, V, for_each_operand, map_operands};

/// The least number of instructions, as [`Module::write`] lays them out, that a value must be
/// held over without a read.
pub(super) const GAP: usize = 400;
/// The least number of values held at once somewhere in between.
pub(super) const PRESSURE: usize = 64;
/// The most steps to make one value again.
const STEPS: usize = 8;

/// How to make a value again: what it needs held, and the steps (operands first).
#[derive(Default)]
struct Recipe {
    held: Vec<u32>,
    steps: Vec<u32>,
}

impl Module {
    /// See the module notes. How many values are made again.
    pub(super) fn remake_far(&mut self, gap: usize, pressure: usize) -> usize {
        let mut all = 0;
        for _ in 0..4 {
            let n = self.remake_far_once(gap, pressure);
            all += n;
            if n == 0 {
                break;
            }
        }
        all
    }

    /// Whether a value may be made again: an integer step or a move of bits.
    fn remakeable(&self, id: u32) -> bool {
        let inst = &self.insts[id as usize];
        let bits = |v: V| self.int_bits(self.type_of(v));
        match &inst.op {
            // (a sum of floats: not a product, which a sum behind it could take in unrounded)
            Op::Bin(Bin::Add | Bin::Sub | Bin::ExactAdd, a, b)
                if [*a, *b].iter().all(|&v| self.is_float32(self.type_of(v))) =>
            {
                true
            }
            Op::Bin(Bin::Add | Bin::Sub | Bin::Mul | Bin::And | Bin::Or | Bin::Xor | Bin::Shl | Bin::LShr | Bin::AShr, ..) => {
                self.int_bits(inst.ty).is_some_and(|n| n <= 32)
            }
            Op::Cast(Cast::Bitcast | Cast::Trunc | Cast::ZExt | Cast::SExt, a) => {
                self.int_bits(inst.ty).is_none_or(|n| n <= 32) && bits(*a).is_none_or(|n| n <= 32)
            }
            Op::Cmp(_, a, _) => bits(*a).is_some_and(|n| n <= 32),
            // (UMin and its like, Ubfe and its like)
            Op::Call(f, _) => matches!(
                self.funcs[*f as usize].name.as_str(),
                "dx.op.binary.i32" | "dx.op.tertiary.i32"
            ),
            _ => false,
        }
    }

    fn is_float32(&self, ty: Ty) -> bool {
        matches!(self.types[ty.0 as usize], TypeDef::Float)
    }

    /// The value whose bits `id` has: a register holds both.
    fn bits_of(&self, mut id: u32) -> u32 {
        while let Op::Cast(Cast::Bitcast, V::Inst(from)) = self.insts[id as usize].op {
            id = from;
        }
        id
    }

    /// Whether `id` reads an operand of its own in other lanes than those that get to it.
    fn reads_other_lanes(&self, id: u32) -> bool {
        let Op::Call(f, _) = &self.insts[id as usize].op else {
            return false;
        };
        let name = &self.funcs[*f as usize].name;
        name.starts_with("dx.op.wave") || name.starts_with("dx.op.quad")
    }

    fn remake_far_once(&mut self, gap: usize, pressure: usize) -> usize {
        if self.blocks.is_empty() {
            return 0;
        }
        let tree = self.dominator_tree();
        let (cross, words, live_in, _, peaks, peak) = self.compute_liveness_info(&tree);
        if peak < pressure || words == 0 {
            return 0;
        }
        let depth = self.loop_depths(&tree);
        let nb = self.blocks.len();
        // Where each block begins, and how many crowded blocks lie before it.
        let (mut start, mut crowded, mut end) = (vec![usize::MAX; nb], vec![0usize; nb], vec![0usize; nb]);
        let (mut at, mut hot) = (0, 0);
        for &b in &tree.order {
            start[b] = at;
            crowded[b] = hot;
            hot += usize::from(peaks[b] >= pressure);
            at += self.blocks[b].body.len() + 1;
            end[b] = at - 1;
        }
        // Every read of a value of a block's body: where, in which block, in other lanes or not.
        let mut reads: FxHashMap<u32, Vec<(usize, usize, bool)>> = FxHashMap::default();
        let mut home: FxHashMap<u32, (usize, usize)> = FxHashMap::default();
        for &b in &tree.order {
            for &p in &self.blocks[b].phis {
                if let Op::Phi(from) = &self.insts[p as usize].op {
                    for &(v, f) in from {
                        if let V::Inst(u) = v {
                            reads.entry(u).or_default().push((end[f], f, false));
                        }
                    }
                }
            }
            for (k, &id) in self.blocks[b].body.iter().enumerate() {
                home.insert(id, (start[b] + k, b));
                let lanes = self.reads_other_lanes(id);
                for_each_operand(&self.insts[id as usize].op, |v| {
                    if let V::Inst(u) = v {
                        reads.entry(u).or_default().push((start[b] + k, b, lanes));
                    }
                });
            }
            if let Some(Term::CondBr(V::Inst(u), ..)) = self.blocks[b].term {
                reads.entry(u).or_default().push((end[b], b, false));
            }
        }
        // The values read again far below, by the block that dominates those reads.
        let mut groups: BTreeMap<usize, Vec<u32>> = BTreeMap::new();
        for &b in &tree.order {
            for &id in &self.blocks[b].body {
                if cross[id as usize] == u32::MAX || !self.remakeable(id) {
                    continue;
                }
                let Some(all) = reads.get_mut(&id) else { continue };
                all.sort_unstable();
                let mut before = home[&id];
                let mut cut = None;
                for (k, &(pos, block, _)) in all.iter().enumerate() {
                    if pos >= before.0 + gap && crowded[block] > crowded[before.1] {
                        cut = Some((k, before));
                    }
                    before = (pos, block);
                }
                let Some((k, before)) = cut else { continue };
                let far = &all[k..];
                if far.iter().any(|r| r.2) {
                    continue;
                }
                let mut to = far[1..].iter().fold(far[0].1, |a, r| tree.common(a, r.1));
                // Not once for each turn of a loop the value is made outside of.
                while depth[to] > depth[b] && to != b {
                    to = tree.idom[to];
                }
                if to != b && start[to] >= before.0 + gap && crowded[to] > crowded[before.1] {
                    groups.entry(start[to]).or_default().push(id);
                }
            }
        }
        let block_at: FxHashMap<usize, usize> = tree.order.iter().map(|&b| (start[b], b)).collect();
        let mut made = 0;
        for (place, mut group) in groups {
            let to = block_at[&place];
            let live = |u: u32| {
                let c = cross[u as usize];
                c != u32::MAX && live_in[to * words + (c as usize) / 64] >> (c & 63) & 1 != 0
            };
            // Held under any name but those that are to be made again.
            let mut names: FxHashMap<u32, Vec<u32>> = FxHashMap::default();
            for u in (0..cross.len() as u32).filter(|&u| live(u)) {
                names.entry(self.bits_of(u)).or_default().push(u);
            }
            let wanted: HashSet<u32> = group.iter().copied().collect();
            let held = |u: u32| {
                names.get(&self.bits_of(u)).is_some_and(|n| n.iter().any(|v| !wanted.contains(v)))
            };
            let weight = |m: &Module, u: u32| usize::from(m.int_bits(m.insts[u as usize].ty) != Some(1));
            let recipes = loop {
                let wanted: HashSet<u32> = group.iter().copied().collect();
                let recipes: Vec<Option<Recipe>> =
                    group.iter().map(|&id| self.recipe(id, &wanted, &held)).collect();
                let mut needed: FxHashMap<u32, usize> = FxHashMap::default();
                for u in recipes.iter().flatten().flat_map(|r| &r.held) {
                    *needed.entry(*u).or_default() += 1;
                }
                // Out: what cannot be made, and what needs as much held for it alone as it frees.
                let keep: Vec<bool> = group
                    .iter()
                    .zip(&recipes)
                    .map(|(&id, r)| {
                        r.as_ref().is_some_and(|r| {
                            // (a name for the bits of a value that is held frees nothing)
                            let named = |&s: &u32| matches!(self.insts[s as usize].op, Op::Cast(Cast::Bitcast, _));
                            if r.steps.iter().all(named) {
                                return false;
                            }
                            let own = r.held.iter().filter(|u| needed[u] == 1).count();
                            own == 0 || own < weight(self, id)
                        })
                    })
                    .collect();
                if keep.iter().all(|&k| k) {
                    let frees: usize = group.iter().map(|&id| weight(self, id)).sum();
                    if frees <= needed.len() {
                        group.clear();
                    }
                    break recipes;
                }
                let mut k = keep.iter();
                group.retain(|_| *k.next().unwrap());
            };
            if group.is_empty() {
                continue;
            }
            // Made at the block's beginning, each step once.
            let recipes: Vec<Recipe> = recipes.into_iter().flatten().collect();
            let mut steps = Vec::new();
            let mut again = self.hidden_operands(&tree, to, &live, &recipes, &mut steps);
            for &id in recipes.iter().flat_map(|r| &r.steps) {
                if again.contains_key(&id) {
                    continue;
                }
                let mut inst = self.insts[id as usize].clone();
                map_operands(&mut inst.op, |v| match v {
                    V::Inst(u) => again.get(&u).copied().unwrap_or(v),
                    _ => v,
                });
                let new = self.insts.len() as u32;
                self.insts.push(inst);
                steps.push(new);
                again.insert(id, V::Inst(new));
            }
            again.retain(|id, _| group.contains(id));
            self.read_remade(&tree, to, &again);
            steps.append(&mut self.blocks[to].body);
            self.blocks[to].body = steps;
            made += group.len();
        }
        made
    }

    /// What the steps of `recipes` are made of, each behind a sum with a nought that the driver
    /// does not see, by the value it stands for. The new instructions go to `steps`.
    fn hidden_operands(
        &mut self,
        tree: &Tree,
        to: usize,
        live: &dyn Fn(u32) -> bool,
        recipes: &[Recipe],
        steps: &mut Vec<u32>,
    ) -> FxHashMap<u32, V> {
        let made: HashSet<u32> = recipes.iter().flat_map(|r| &r.steps).copied().collect();
        let mut operands: Vec<u32> = Vec::new();
        for &id in recipes.iter().flat_map(|r| &r.steps) {
            for_each_operand(&self.insts[id as usize].op, |v| {
                if let V::Inst(u) = v
                    && !made.contains(&u)
                    && !operands.contains(&u)
                {
                    operands.push(u);
                }
            });
        }
        let i32t = self.int(32);
        operands.retain(|&u| {
            let ty = self.insts[u as usize].ty;
            ty == i32t || self.is_float32(ty)
        });
        // A word of a constant block, the last that is held here anyway; else what is at hand.
        let mut scalar = None;
        for &b in &tree.order {
            if b == to || !Self::dominates(&tree.idom, b, to) {
                continue;
            }
            for &id in &self.blocks[b].body {
                if self.insts[id as usize].ty == i32t
                    && let Op::Extract(V::Inst(row), _) = self.insts[id as usize].op
                    && let Op::Call(f, _) = &self.insts[row as usize].op
                    && self.funcs[*f as usize].name == "dx.op.cbufferLoadLegacy.i32"
                    && (scalar.is_none() || live(id))
                {
                    scalar = Some(id);
                }
            }
        }
        let scalar = scalar.or_else(|| {
            operands.iter().copied().find(|&u| self.insts[u as usize].ty == i32t)
        });
        let mut hidden = FxHashMap::default();
        let Some(scalar) = scalar else { return hidden };
        let one = self.i32(1);
        let mut step = |m: &mut Module, ty: Ty, op: Op| {
            m.insts.push(Inst { ty, op });
            let id = m.insts.len() as u32 - 1;
            steps.push(id);
            V::Inst(id)
        };
        let next = step(self, i32t, Op::Bin(Bin::Add, V::Inst(scalar), one));
        let even = step(self, i32t, Op::Bin(Bin::Mul, next, V::Inst(scalar)));
        let nought = step(self, i32t, Op::Bin(Bin::And, even, one));
        for u in operands {
            let ty = self.insts[u as usize].ty;
            let v = if ty == i32t {
                step(self, i32t, Op::Bin(Bin::Add, V::Inst(u), nought))
            } else {
                let bits = step(self, i32t, Op::Cast(Cast::Bitcast, V::Inst(u)));
                let same = step(self, i32t, Op::Bin(Bin::Add, bits, nought));
                step(self, ty, Op::Cast(Cast::Bitcast, same))
            };
            hidden.insert(u, v);
        }
        hidden
    }

    /// The way to make `id` again where `held` says what is held; other values that are made
    /// again there too (`wanted`) are made, not held.
    fn recipe(&self, id: u32, wanted: &HashSet<u32>, held: &dyn Fn(u32) -> bool) -> Option<Recipe> {
        fn walk(
            m: &Module,
            id: u32,
            first: bool,
            wanted: &HashSet<u32>,
            held: &dyn Fn(u32) -> bool,
            out: &mut Recipe,
        ) -> bool {
            if out.steps.contains(&id) || out.held.contains(&id) {
                return true;
            }
            if !first && !wanted.contains(&id) {
                if held(id) {
                    return true;
                }
                if !m.remakeable(id) {
                    // (A view is a scalar, and not one of the values counted.)
                    out.held.push(id);
                    return m.is_counted_scalar(id);
                }
            }
            let mut operands = Vec::new();
            for_each_operand(&m.insts[id as usize].op, |v| {
                if let V::Inst(u) = v {
                    operands.push(u);
                }
            });
            if !operands.into_iter().all(|u| walk(m, u, false, wanted, held, out)) {
                return false;
            }
            out.steps.push(id);
            out.steps.len() <= STEPS
        }
        let mut out = Recipe::default();
        walk(self, id, true, wanted, held, &mut out).then_some(out)
    }

    /// Every read at or behind block `to` of a value of `again` reads the one made there.
    fn read_remade(&mut self, tree: &Tree, to: usize, again: &FxHashMap<u32, V>) {
        let new = |v: V| match v {
            V::Inst(u) => again.get(&u).copied().unwrap_or(v),
            _ => v,
        };
        for &b in &tree.order {
            for p in self.blocks[b].phis.clone() {
                if let Op::Phi(from) = &mut self.insts[p as usize].op {
                    for (v, f) in from {
                        if Self::dominates(&tree.idom, to, *f) {
                            *v = new(*v);
                        }
                    }
                }
            }
            if !Self::dominates(&tree.idom, to, b) {
                continue;
            }
            for id in self.blocks[b].body.clone() {
                map_operands(&mut self.insts[id as usize].op, new);
            }
            if let Some(Term::CondBr(v, t, f)) = self.blocks[b].term {
                self.blocks[b].term = Some(Term::CondBr(new(v), t, f));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::pr3145_tests::{Kit, kit, random_program, run};
    use super::*;
    use crate::emit::bitcode::pred;

    /// `rounds` blocks after one another that hold many values, between two uses of a place
    /// made of two values: `x*10|1`, `y*10|1` and their sums with `x&7` and `y&7`.
    fn long_program(rounds: usize) -> (Module, usize, usize) {
        let Kit { mut m, b: first, .. } = kit();
        let i32t = m.int(32);
        let array = m.array(64, i32t);
        let group = m.global("group", array, 3);
        let last = m.new_block();
        let k = |m: &mut Module, n: u32| m.i32(n);
        let (ten, one, seven) = (k(&mut m, 10), k(&mut m, 1), k(&mut m, 7));
        let load = |m: &mut Module, b: usize, n: u32| {
            let at = m.i32(n);
            let p = m.element(b, group, at);
            m.load(b, p)
        };
        let (x, y) = (load(&mut m, first, 0), load(&mut m, first, 1));
        let mut place = Vec::new();
        for v in [x, y] {
            let t = m.bin(first, Bin::Mul, v, ten);
            let o = m.bin(first, Bin::Or, t, one);
            let l = m.bin(first, Bin::And, v, seven);
            let s = m.bin(first, Bin::Add, o, l);
            place.extend([t, o, l, s]);
        }
        let store = |m: &mut Module, b: usize, n: u32, v: V| {
            let at = m.i32(n);
            let p = m.element(b, group, at);
            m.store(b, p, v);
        };
        for (n, &v) in place.iter().enumerate() {
            store(&mut m, first, 8 + n as u32, v);
        }
        let mut b = first;
        for r in 0..rounds {
            let next = m.new_block();
            m.terminate(b, Term::Br(next));
            b = next;
            let held: Vec<V> = (0..12).map(|n| load(&mut m, b, n)).collect();
            let sum = held.iter().skip(1).fold(held[0], |a, &v| m.bin(b, Bin::Add, a, v));
            let zero = m.i32(r as u32);
            let odd = m.cmp(b, pred::NE, sum, zero);
            let (yes, join) = (m.new_block(), m.new_block());
            m.terminate(b, Term::CondBr(odd, yes, join));
            store(&mut m, yes, 20, sum);
            m.terminate(yes, Term::Br(join));
            b = join;
        }
        m.terminate(b, Term::Br(last));
        for (n, &v) in place.iter().enumerate() {
            store(&mut m, last, 32 + n as u32, v);
        }
        store(&mut m, last, 41, y);
        m.terminate(last, Term::Ret);
        (m, first, last)
    }

    #[test]
    fn a_group_of_values_is_made_again_of_what_it_is_made_of() {
        let (mut m, first, last) = long_program(8);
        assert_eq!(m.remake_far(60, 8), 8);
        // The last block reads nothing of the first but x and y.
        let made: HashSet<u32> = m.blocks[last].body.iter().copied().collect();
        let mut from_first = HashSet::new();
        for &id in &m.blocks[last].body {
            for_each_operand(&m.insts[id as usize].op, |v| {
                if let V::Inst(u) = v
                    && !made.contains(&u)
                {
                    assert!(m.blocks[first].body.contains(&u));
                    from_first.insert(u);
                }
            });
        }
        assert_eq!(from_first.len(), 2);
        assert_eq!(m.remake_far(60, 8), 0, "nothing is left to make again");
    }

    #[test]
    fn nothing_changes_near_or_without_pressure() {
        let (mut m, ..) = long_program(8);
        assert_eq!(m.remake_far(4000, 8), 0);
        assert_eq!(m.remake_far(60, 200), 0);
    }

    /// With the least gap and pressure nearly every value that can be is made again; what the
    /// programs store stays what it was.
    #[test]
    fn random_programs_store_what_they_stored() {
        let mut remade = 0;
        for seed in 1..=400u64 {
            let plain = random_program(seed);
            let mut m = random_program(seed);
            remade += m.remake_far(1, 1);
            for n in 0..6u32 {
                let inputs: Vec<u32> = (0..7u32)
                    .map(|i| (seed as u32 ^ n).wrapping_mul(0x9E37_79B9).rotate_left(i * 5) ^ (i << 28))
                    .collect();
                assert_eq!(run(&m, &inputs), run(&plain, &inputs), "seed {seed}");
            }
        }
        assert!(remade > 100, "{remade} values made again");
    }
}
