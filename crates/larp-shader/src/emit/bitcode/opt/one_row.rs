//! One row of a table read where several rows were read and one of them kept.
//!
//! A light's shape has seven planes. The console reads them all before a loop over them and
//! picks one in each turn: seven rows of four values, 28 registers, held through all of the
//! light's own work. On RDNA 2 some twenty of the lighting programs are at their fullest just
//! there (in `CS_IrradianceCache_Shade`, a53a7977fe762268, at eight places). A row picked by
//! its number needs four registers and is read where it is wanted.
//!
//! Exact: each lane reads the row whose value it kept, from a buffer that is only read, and no
//! write to a buffer or a picture lies on any way between the old read and the new one.

use std::collections::{BTreeMap, HashSet};

use super::{Bin, Cast, Effect, FxHashMap, Module, Op, V, for_each_operand, successors};

/// The least number of rows, and of values of a row, for which it is done.
const ROWS: usize = 4;
const PARTS: usize = 3;

/// One value of a row, and whether its bits are read as another type.
#[derive(Clone, Copy, PartialEq)]
struct Part {
    load: u32,
    lane: u32,
    cast: bool,
}

/// A chain of selections: the conditions from the outermost to the innermost, the values.
struct Chain {
    root: u32,
    at: usize,
    lane: u32,
    cast: bool,
}

impl Module {
    /// See the module notes. How many reads of one row are made.
    pub(super) fn one_row(&mut self) -> usize {
        let effects = self.effects();
        let mut home: FxHashMap<u32, (usize, usize)> = FxHashMap::default();
        for (b, block) in self.blocks.iter().enumerate() {
            for (k, &id) in block.body.iter().enumerate() {
                home.insert(id, (b, k));
            }
        }
        // (a write to memory other groups see; the group's own memory is not a buffer)
        let writes: Vec<Vec<usize>> = self
            .blocks
            .iter()
            .map(|block| {
                let call = |&(_, &id): &(usize, &u32)| {
                    matches!(self.insts[id as usize].op, Op::Call(..)) && self.class(&effects, id) == Effect::Writes
                };
                block.body.iter().enumerate().filter(call).map(|(k, _)| k).collect()
            })
            .collect();
        let mut made = 0;
        for b in 0..self.blocks.len() {
            let mut inner: HashSet<u32> = HashSet::default();
            let mut found: BTreeMap<(Vec<u32>, Vec<u32>), Vec<Chain>> = BTreeMap::new();
            for (at, &root) in self.blocks[b].body.iter().enumerate().rev() {
                if inner.contains(&root) {
                    continue;
                }
                let (mut conds, mut parts, mut links) = (Vec::new(), Vec::new(), Vec::new());
                let mut v = V::Inst(root);
                while let V::Inst(id) = v
                    && let Op::Select(c, yes, no) = self.insts[id as usize].op
                    && home.get(&id).is_some_and(|h| h.0 == b)
                {
                    conds.push(c);
                    parts.push(self.part_of_row(yes));
                    links.push(id);
                    v = no;
                }
                if conds.len() + 1 < ROWS {
                    continue;
                }
                parts.push(self.part_of_row(v));
                let Some(parts) = parts.into_iter().collect::<Option<Vec<Part>>>() else { continue };
                let rows: HashSet<u32> = parts.iter().map(|p| p.load).collect();
                let (lane, cast) = (parts[0].lane, parts[0].cast);
                if rows.len() < ROWS || parts.iter().any(|p| p.lane != lane || p.cast != cast) {
                    continue;
                }
                let Some(conds) = conds
                    .into_iter()
                    .map(|c| if let V::Inst(c) = c { Some(c) } else { None })
                    .collect::<Option<Vec<u32>>>()
                else {
                    continue;
                };
                inner.extend(links);
                let loads = parts.iter().map(|p| p.load).collect();
                found.entry((conds, loads)).or_default().push(Chain { root, at, lane, cast });
            }
            // From the last place to the first, so that the places before stay right.
            let mut found: Vec<_> = found
                .into_iter()
                .filter(|(_, chains)| chains.len() >= PARTS)
                .map(|(key, chains)| (chains.iter().map(|c| c.at).min().unwrap(), key, chains))
                .collect();
            found.sort_by_key(|f| std::cmp::Reverse(f.0));
            for (at, (conds, loads), chains) in found {
                if !self.same_table(&loads) || self.written_between(&loads, (b, at), &home, &writes) {
                    continue;
                }
                let conds: Vec<V> = conds.into_iter().map(V::Inst).collect();
                let mut new = Vec::new();
                let load = self.read_one_row(&conds, &loads, &mut new);
                for c in &chains {
                    let whole = self.insts[c.root as usize].ty;
                    let part = Op::Extract(V::Inst(load), c.lane);
                    self.insts[c.root as usize].op = if c.cast {
                        let part_ty = self.type_of(self.uncast_operand(c.root));
                        Op::Cast(Cast::Bitcast, self.put(&mut new, part_ty, part))
                    } else {
                        part
                    };
                    debug_assert_eq!(whole, self.insts[c.root as usize].ty);
                }
                self.blocks[b].body.splice(at..at, new);
                made += 1;
            }
        }
        made
    }

    /// The value a kept value's bits come from (`root` is a selection of casts).
    fn uncast_operand(&self, root: u32) -> V {
        if let Op::Select(_, V::Inst(yes), _) = self.insts[root as usize].op
            && let Op::Cast(Cast::Bitcast, bits) = self.insts[yes as usize].op
        {
            return bits;
        }
        unreachable!("a row's value without its cast")
    }

    fn part_of_row(&self, v: V) -> Option<Part> {
        let (v, cast) = match self.op_of(v)? {
            &Op::Cast(Cast::Bitcast, bits) => (bits, true),
            _ => (v, false),
        };
        let &Op::Extract(V::Inst(load), lane @ 0..=3) = self.op_of(v)? else {
            return None;
        };
        self.raw_srv_load(load)?;
        Some(Part { load, lane, cast })
    }

    /// Whether the reads differ in their place alone (and in which values of the row they want).
    fn same_table(&self, loads: &[u32]) -> bool {
        let args = |l: u32| match &self.insts[l as usize].op {
            Op::Call(f, a) if a.len() == 6 && self.int_k(a[4]).is_some() => Some((*f, a[0], a[1], a[3], a[5])),
            _ => None,
        };
        let first = args(loads[0]);
        first.is_some() && loads.iter().all(|&l| args(l) == first)
    }

    /// Whether a way from one of `loads` to `to` that does not go through that read again has a
    /// write on it.
    fn written_between(
        &self,
        loads: &[u32],
        to: (usize, usize),
        home: &FxHashMap<u32, (usize, usize)>,
        writes: &[Vec<usize>],
    ) -> bool {
        let mut froms: Vec<(usize, usize)> = Vec::new();
        for l in loads {
            let Some(&h) = home.get(l) else { return true };
            // (the first of a block's reads stands for the others)
            match froms.iter_mut().find(|f| f.0 == h.0) {
                Some(f) => f.1 = f.1.min(h.1),
                None => froms.push(h),
            }
        }
        let mut before: Vec<Vec<usize>> = vec![Vec::new(); self.blocks.len()];
        for (b, block) in self.blocks.iter().enumerate() {
            for &s in successors(block.term).iter() {
                before[s].push(b);
            }
        }
        froms.into_iter().any(|from| {
            if from.0 == to.0 {
                return writes[to.0].iter().any(|&k| from.1 < k && k < to.1);
            }
            let walk = |start: Vec<usize>, next: &dyn Fn(usize) -> Vec<usize>| {
                let mut seen = vec![false; self.blocks.len()];
                let mut work = start;
                while let Some(b) = work.pop() {
                    if b != from.0 && !std::mem::replace(&mut seen[b], true) {
                        work.extend(next(b));
                    }
                }
                seen
            };
            let ahead = |b: usize| successors(self.blocks[b].term).to_vec();
            let after = walk(ahead(from.0), &ahead);
            // (`to`'s own block counts whole only where a way leads from it back to it)
            let until = walk(before[to.0].clone(), &|b| before[b].clone());
            writes[from.0].iter().any(|&k| k > from.1)
                || writes[to.0].iter().any(|&k| k < to.1)
                || (0..self.blocks.len()).any(|b| after[b] && until[b] && !writes[b].is_empty())
        })
    }

    fn put(&mut self, new: &mut Vec<u32>, ty: super::Ty, op: Op) -> V {
        let id = self.insts.len() as u32;
        self.insts.push(super::Inst { ty, op });
        new.push(id);
        V::Inst(id)
    }

    /// The read of the row that `conds` pick of `loads` (one more than the conditions: the last
    /// is read where none holds).
    fn read_one_row(&mut self, conds: &[V], loads: &[u32], new: &mut Vec<u32>) -> u32 {
        let args = |m: &Module, l: u32| match &m.insts[l as usize].op {
            Op::Call(_, a) => a.clone(),
            _ => unreachable!("a row's read"),
        };
        let places: Vec<V> = loads.iter().map(|&l| args(self, l)[2]).collect();
        // Places made by the same steps are made once, of the picked numbers.
        let mut picked = places.clone();
        for k in 0..places.len() {
            if picked[k] != places[k] || places[..k].iter().any(|&p| self.same_step(p, places[k])) {
                continue;
            }
            let alike: Vec<bool> = places.iter().map(|&p| self.same_step(p, places[k])).collect();
            if alike.iter().filter(|&&a| a).count() < 2 {
                continue;
            }
            let of: Vec<V> = places.iter().zip(&alike).map(|(&p, &a)| if a { p } else { places[k] }).collect();
            let one = self.picked_step(conds, &of, new);
            for (p, _) in picked.iter_mut().zip(&alike).filter(|(_, a)| **a) {
                *p = one;
            }
        }
        let place = self.picked_value(conds, &picked, new);
        let mask = loads.iter().map(|&l| self.int_k(args(self, l)[4]).map_or(15, |k| k.1)).fold(0, |a, m| a | m);
        let mut inst = self.insts[loads[0] as usize].clone();
        let mask = self.i8(mask as u8);
        if let Op::Call(_, a) = &mut inst.op {
            a[2] = place;
            a[4] = mask;
        }
        let V::Inst(load) = self.put(new, inst.ty, inst.op) else { unreachable!() };
        load
    }

    /// Whether two values are made by the same exact step of integers.
    fn same_step(&self, a: V, b: V) -> bool {
        a == b
            || match (self.op_of(a), self.op_of(b)) {
                (Some(Op::Bin(x, p, _)), Some(Op::Bin(y, _, _))) => {
                    x == y && self.type_of(a) == self.type_of(b) && self.int_bits(self.type_of(*p)) == Some(32)
                        && !matches!(x, Bin::UDiv | Bin::SDiv | Bin::URem)
                }
                (Some(Op::Call(f, p)), Some(Op::Call(g, q))) => {
                    f == g && p.first() == q.first()
                        && matches!(self.funcs[*f as usize].name.as_str(), "dx.op.binary.i32" | "dx.op.tertiary.i32")
                }
                _ => false,
            }
    }

    /// The value `conds` pick of `of`, its steps made once where all are made alike.
    fn picked_step(&mut self, conds: &[V], of: &[V], new: &mut Vec<u32>) -> V {
        if of.iter().all(|&v| v == of[0]) {
            return of[0];
        }
        if !of.iter().all(|&v| self.same_step(v, of[0])) {
            return self.picked_value(conds, of, new);
        }
        let columns: Vec<Vec<V>> = of
            .iter()
            .map(|&v| {
                let mut operands = Vec::new();
                for_each_operand(self.op_of(v).unwrap(), |o| operands.push(o));
                operands
            })
            .collect();
        let made: Vec<V> = (0..columns[0].len())
            .map(|k| {
                let column: Vec<V> = columns.iter().map(|c| c[k]).collect();
                self.picked_step(conds, &column, new)
            })
            .collect();
        let V::Inst(first) = of[0] else { unreachable!("a step without an instruction") };
        let mut inst = self.insts[first as usize].clone();
        match &mut inst.op {
            Op::Bin(_, a, b) => (*a, *b) = (made[0], made[1]),
            Op::Call(_, a) => a.clone_from(&made),
            _ => unreachable!("not a step"),
        }
        self.put(new, inst.ty, inst.op)
    }

    fn picked_value(&mut self, conds: &[V], of: &[V], new: &mut Vec<u32>) -> V {
        let mut v = of[conds.len()];
        let ty = self.type_of(v);
        for (&c, &yes) in conds.iter().zip(of).rev() {
            if yes != v {
                v = self.put(new, ty, Op::Select(c, yes, v));
            }
        }
        v
    }
}

#[cfg(test)]
mod tests {
    use super::super::pr3145_tests::{Kit, kit};
    use super::*;
    use crate::emit::bitcode::{Attr, Term, pred};

    /// Seven rows of four values read before a loop, one of them kept in the loop's turn, as in
    /// a light's planes. The loop writes to a buffer (`write`); the table may be written (`uav`).
    fn planes(write: bool, uav: bool) -> (Module, usize, usize) {
        let Kit { mut m, b: first, writes, .. } = kit();
        let i32t = m.int(32);
        let i8t = m.int(8);
        let props = m.named_struct("dx.types.ResourceProperties", vec![i32t, i32t]);
        let row = m.named_struct("dx.types.ResRet.i32", vec![i32t; 5]);
        let ty = m.func_ty(i32t, vec![i32t, i32t, props]);
        let annotate = m.function("dx.op.annotateHandle", ty, Some(Attr::ReadNone), false);
        let ty = m.func_ty(row, vec![i32t, i32t, i32t, i32t, i8t, i32t]);
        let read = m.function("dx.op.rawBufferLoad.i32", ty, Some(Attr::ReadOnly), false);
        let (turn, done) = (m.new_block(), m.new_block());
        let (kind, zero, one) = (m.i32(if uav { 0x100b } else { 11 }), m.i32(0), m.i32(1));
        let words = m.aggregate(props, &[kind, zero]);
        let op = m.i32(216);
        let table = m.call(first, annotate, vec![op, zero, words]);
        let group = m.global("group", i32t, 3);
        let base = m.load(first, group);
        let (op, mask, four, none) = (m.i32(139), m.i8(15), m.i32(4), m.undef(i32t));
        let rows: Vec<Vec<V>> = (0..7)
            .map(|r| {
                let far = m.i32(160 + 32 * r);
                let at = m.bin(first, Bin::Add, base, far);
                let read = m.call(first, read, vec![op, table, at, none, mask, four]);
                (0..4).map(|lane| m.extract(first, read, lane)).collect()
            })
            .collect();
        m.terminate(first, Term::Br(turn));
        let n = m.phi(turn, i32t);
        let mut kept = rows[0].clone();
        for (r, row) in rows.iter().enumerate().skip(1) {
            let r = m.i32(r as u32);
            let this = m.cmp(turn, pred::EQ, n, r);
            for (v, &other) in kept.iter_mut().zip(row) {
                *v = m.select(turn, this, other, *v);
            }
        }
        for v in kept {
            m.store(turn, group, v);
        }
        if write {
            m.call(turn, writes, vec![n, n]);
        }
        let next = m.bin(turn, Bin::Add, n, one);
        let seven = m.i32(7);
        let more = m.cmp(turn, pred::ULT, next, seven);
        m.terminate(turn, Term::CondBr(more, turn, done));
        m.set_phi(n, vec![(zero, first), (next, turn)]);
        m.terminate(done, Term::Ret);
        (m, first, turn)
    }

    fn reads(m: &Module, b: usize) -> Vec<u32> {
        let read = |&&id: &&u32| m.raw_srv_load(id).is_some();
        m.blocks[b].body.iter().filter(read).copied().collect()
    }

    #[test]
    fn the_kept_row_alone_is_read_where_it_is_kept() {
        let (mut m, first, turn) = planes(false, false);
        assert_eq!(m.one_row(), 1);
        m.drop_dead();
        assert!(reads(&m, first).is_empty());
        let [read] = reads(&m, turn)[..] else { panic!("one read") };
        // The place: the base and a picked number, not seven sums.
        let Op::Call(_, args) = &m.insts[read as usize].op else { panic!() };
        let Some(&Op::Bin(Bin::Add, base, V::Inst(mut far))) = m.op_of(args[2]) else {
            panic!("a sum")
        };
        assert!(matches!(m.op_of(base), Some(Op::Load(_))));
        let mut numbers = Vec::new();
        while let Op::Select(_, yes, no) = m.insts[far as usize].op {
            numbers.push(m.int_k(yes).unwrap().1);
            match no {
                V::Inst(next) => far = next,
                last => {
                    numbers.push(m.int_k(last).unwrap().1);
                    break;
                }
            }
        }
        assert_eq!(numbers, [352, 320, 288, 256, 224, 192, 160]);
        // All four stored values are of that read, in order.
        let lanes: Vec<u32> = m.blocks[turn]
            .body
            .iter()
            .filter_map(|&id| match m.insts[id as usize].op {
                Op::Extract(V::Inst(from), lane) if from == read => Some(lane),
                _ => None,
            })
            .collect();
        assert_eq!(lanes, [0, 1, 2, 3]);
    }

    #[test]
    fn rows_stay_read_before_where_something_may_write_them() {
        for (write, uav) in [(true, false), (false, true)] {
            let (mut m, first, turn) = planes(write, uav);
            assert_eq!(m.one_row(), 0, "write {write}, written table {uav}");
            m.drop_dead();
            assert!(reads(&m, turn).is_empty());
            assert_eq!(reads(&m, first).len(), if uav { 0 } else { 7 });
        }
    }

    /// What a program of one lane stores: `group` is the base, a row's value is made of its place.
    fn stored(m: &Module, base: u32) -> Vec<u32> {
        let mut at: FxHashMap<u32, u32> = FxHashMap::default();
        let mut out = Vec::new();
        let (mut b, mut from) = (0, usize::MAX);
        loop {
            let block = &m.blocks[b];
            let get = |at: &FxHashMap<u32, u32>, v: V| match v {
                V::Inst(i) => at[&i],
                v => m.int_k(v).map_or(0, |k| k.1 as u32),
            };
            for &p in &block.phis {
                let Op::Phi(ways) = &m.insts[p as usize].op else { panic!() };
                let v = get(&at, ways.iter().find(|w| w.1 == from).unwrap().0);
                at.insert(p, v);
            }
            for &id in &block.body {
                let g = |v: V| get(&at, v);
                let v = match &m.insts[id as usize].op {
                    Op::Bin(Bin::Add, x, y) => g(*x).wrapping_add(g(*y)),
                    Op::Bin(Bin::Or, x, y) => g(*x) | g(*y),
                    Op::Bin(Bin::And, x, y) => g(*x) & g(*y),
                    Op::Bin(Bin::LShr, x, y) => g(*x) >> g(*y),
                    Op::Bin(op, ..) => panic!("{op:?}"),
                    Op::Cmp(pred::EQ, x, y) => u32::from(g(*x) == g(*y)),
                    Op::Cmp(pred::NE, x, y) => u32::from(g(*x) != g(*y)),
                    Op::Select(c, x, y) => if g(*c) != 0 { g(*x) } else { g(*y) },
                    Op::Extract(V::Inst(row), lane) => (at[row] ^ lane << 29).wrapping_mul(0x9E37_79B9),
                    Op::Load(_) => base,
                    Op::Store(_, v) => {
                        out.push(g(*v));
                        0
                    }
                    Op::Call(f, args) => match m.funcs[*f as usize].name.as_str() {
                        "dx.op.binary.i32" => g(args[0]).min(g(args[1])),
                        "dx.op.rawBufferLoad.i32" => g(args[2]),
                        _ => 0,
                    },
                    op => panic!("{op:?}"),
                };
                at.insert(id, v);
            }
            match block.term {
                Some(Term::Br(t)) => (from, b) = (b, t),
                Some(Term::CondBr(c, t, f)) => (from, b) = (b, if get(&at, c) != 0 { t } else { f }),
                _ => return out,
            }
        }
    }

    /// Rows whose places are made in two ways, as the light's first plane and its others, kept
    /// where conditions hold that may hold together: each case stores what it stored.
    #[test]
    fn each_case_keeps_the_row_it_kept() {
        let build = |shape: u32| {
            let Kit { mut m, b: first, pure, .. } = kit();
            let i32t = m.int(32);
            let i8t = m.int(8);
            let props = m.named_struct("dx.types.ResourceProperties", vec![i32t, i32t]);
            let row = m.named_struct("dx.types.ResRet.i32", vec![i32t; 5]);
            let ty = m.func_ty(i32t, vec![i32t, i32t, props]);
            let annotate = m.function("dx.op.annotateHandle", ty, Some(Attr::ReadNone), false);
            let ty = m.func_ty(row, vec![i32t, i32t, i32t, i32t, i8t, i32t]);
            let read = m.function("dx.op.rawBufferLoad.i32", ty, Some(Attr::ReadOnly), false);
            let (then, last) = (m.new_block(), m.new_block());
            let (kind, zero, one) = (m.i32(11), m.i32(0), m.i32(1));
            let words = m.aggregate(props, &[kind, zero]);
            let op = m.i32(216);
            let table = m.call(first, annotate, vec![op, zero, words]);
            let group = m.global("group", i32t, 3);
            let base = m.load(first, group);
            let (top, twelve, end) = (m.i32(28), m.i32(12), m.i32(0x7fff_ffc0));
            let shift = m.bin(first, Bin::LShr, base, top);
            let low = m.bin(first, Bin::And, shift, twelve);
            let (op, four, none) = (m.i32(139), m.i32(4), m.undef(i32t));
            let rows: Vec<Vec<V>> = (0..7u32)
                .map(|r| {
                    let far = m.i32(160 + 32 * r);
                    // (which rows' places are made the other way changes with the shape)
                    let at = if shape >> r & 1 != 0 {
                        let a = m.bin(first, Bin::Add, base, far);
                        let a = m.bin(first, Bin::Add, a, low);
                        m.call(first, pure, vec![a, end])
                    } else {
                        let a = m.bin(first, Bin::Or, base, far);
                        let a = m.call(first, pure, vec![a, end]);
                        m.bin(first, Bin::Add, a, low)
                    };
                    let mask = m.i8(if r == 3 { 7 } else { 15 });
                    let read = m.call(first, read, vec![op, table, at, none, mask, four]);
                    (0..3).map(|lane| m.extract(first, read, lane)).collect()
                })
                .collect();
            m.terminate(first, Term::Br(then));
            let mut kept = rows[0].clone();
            for (r, row) in rows.iter().enumerate().skip(1) {
                let bit = m.i32(1 << r);
                let bit = m.bin(then, Bin::And, base, bit);
                let holds = m.cmp(then, pred::NE, bit, zero);
                for (v, &other) in kept.iter_mut().zip(row) {
                    *v = m.select(then, holds, other, *v);
                }
            }
            for v in kept {
                let v = m.bin(then, Bin::Add, v, one);
                m.store(then, group, v);
            }
            m.terminate(then, Term::Br(last));
            m.terminate(last, Term::Ret);
            m
        };
        for shape in [0, 1, 0x7f, 0x15, 0x40, 0x3e] {
            let (plain, mut m) = (build(shape), build(shape));
            assert_eq!(m.one_row(), 1);
            m.drop_dead();
            assert_eq!(reads(&m, 1).len(), 1);
            for bits in 0..128u32 {
                for high in [0, 0x4000_0000, 0xf123_4500, 0x7fff_ff80] {
                    let (was, is) = (stored(&plain, bits | high), stored(&m, bits | high));
                    assert_eq!(was.len(), 3);
                    assert_eq!(was, is, "shape {shape:#x}, conditions {bits:#x}, base {high:#x}");
                }
            }
        }
    }
}
