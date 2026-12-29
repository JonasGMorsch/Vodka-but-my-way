//! Joined draws, those of one pipeline behind each other.
//!
//! The engine draws what it sees in an order in which the pipeline changes with every draw or two: of 7,300 joined draws of a frame (12/27, sheet-q21-1) 2,200 have
//! another pipeline than the one before. A row of draws that each change it takes an RX 6800 1.3 us a draw, one with four or more of a kind behind each other next to
//! nothing (`triangles_cost.rs`: `what_a_change_costs`). With 32 of them held back at a time and told to the list by pipeline 1,340 changes are left, and the passes for depth alone
//! have half the calls, because draws with the same values become neighbours and join ([`super::runs`]).
//!
//! Only draws whose order nobody can see are held back: they are solid, test the depth and write it, all the same way, and write the same channels of the same targets and the
//! same stencil value whatever was there. What stays is then the nearest surface, whoever comes first. (Two surfaces at the very same depth are the exception: the last one stays.)
//! Whatever else goes into the list, and other targets, fixed state or barriers, has those held back go first ([`super::recorder::Recorder`]'s `let_go`).
//!
//! `LARP_PC_SORT=<draws held back at most>` (live): none without it.
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use windows::Win32::Graphics::Direct3D12::*;

use super::desc::Graphics;
use super::live::Live;
use super::pipelines::Made;
use super::plan::{Plan, StagePlan, WordsAt};
use super::recorder::Kind;
use super::runs::Groups;
use super::{clock, crash};

/// More are never held back: their places are one byte.
const MOST: u64 = 255;

static WINDOW: Live = Live::new("LARP_PC_SORT");

/// How many draws are held back at most; 0: none. (Not where each draw is measured or named by itself.)
#[inline]
pub(super) fn most() -> usize {
    match WINDOW.get() {
        None | Some(0) => 0,
        Some(n) if clock::wanted() < 2 && !crash::on() => n.min(MOST) as usize,
        Some(_) => 0,
    }
}

#[cfg(test)]
pub(super) fn set(most: u64) {
    WINDOW.set(most);
}

/// What the fixed functions of a pipeline do to the targets, if the order of draws that all do that shows nowhere.
pub(super) fn rule(g: &Graphics) -> Option<u64> {
    let d = &g.depth;
    let nearest = [D3D12_COMPARISON_FUNC_LESS, D3D12_COMPARISON_FUNC_LESS_EQUAL, D3D12_COMPARISON_FUNC_GREATER, D3D12_COMPARISON_FUNC_GREATER_EQUAL];
    if !d.DepthEnable.as_bool() || d.DepthWriteMask != D3D12_DEPTH_WRITE_MASK_ALL || !nearest.contains(&d.DepthFunc) || d.DepthBoundsTestEnable.as_bool() {
        return None;
    }
    let mut of = DefaultHasher::new();
    d.DepthFunc.0.hash(&mut of);
    if d.StencilEnable.as_bool() {
        for f in [&d.FrontFace, &d.BackFace] {
            // (Written with the depth or not at all.)
            let kept = f.StencilDepthFailOp == D3D12_STENCIL_OP_KEEP && [D3D12_STENCIL_OP_REPLACE, D3D12_STENCIL_OP_KEEP].contains(&f.StencilPassOp);
            if f.StencilFunc != D3D12_COMPARISON_FUNC_ALWAYS || !kept {
                return None;
            }
            f.StencilPassOp.0.hash(&mut of);
        }
        d.StencilWriteMask.hash(&mut of);
    }
    if g.blend.AlphaToCoverageEnable.as_bool() {
        return None;
    }
    for i in 0..(g.targets.NumRenderTargets as usize).min(8) {
        let t = &g.blend.RenderTarget[if g.blend.IndependentBlendEnable.as_bool() { i } else { 0 }];
        if t.BlendEnable.as_bool() || t.LogicOpEnable.as_bool() {
            return None;
        }
        t.RenderTargetWriteMask.hash(&mut of);
    }
    (g.targets.NumRenderTargets, d.StencilEnable.as_bool(), g.samples.Count).hash(&mut of);
    Some(of.finish())
}

/// Whether its programs write nothing but the targets.
pub(super) fn only_reads(plan: &Plan) -> bool {
    plan.stages.iter().all(|s| s.root_uavs.is_empty() && s.uavs.is_empty() && !s.reads_rays())
}

/// A joined draw as far as it is worked out.
pub(super) struct Draw {
    /// (Pipelines are never given up as long as there is a renderer; only their states are, long after the last draw.)
    pub(super) twin: *const Made,
    /// Its root signature, and the value for the stencil if that is any matter.
    pub(super) signature: usize,
    pub(super) stencil: Option<u32>,
    /// The bytes of its row, and where that is in the recorder's memory.
    pub(super) row: u32,
    pub(super) at: u64,
    /// The bytes of the pixel program's, which is behind it; and what stands for its values where they part draws ([`super::runs::pixels`]).
    pub(super) pixel: (u32, u64),
    pub(super) groups: Groups,
    /// Of those of [`Held`]: from, to.
    pub(super) arguments: (u32, u32),
    pub(super) words: (u32, u32),
    /// The parameter of its root constants.
    pub(super) words_at: u32,
}

impl Draw {
    pub(super) fn new(twin: *const Made, signature: usize, stencil: Option<u32>, (row, at): (u32, u64), pixel: (u32, u64), groups: Groups) -> Draw {
        Draw { twin, signature, stencil, row, at, pixel, groups, arguments: (0, 0), words: (0, 0), words_at: 0 }
    }
}

/// The draws held back, in the order they came, and what the list has to be told for each.
#[derive(Default)]
pub(super) struct Held {
    rule: u64,
    pub(super) draws: Vec<Draw>,
    pub(super) arguments: Vec<(u32, Kind, u64)>,
    pub(super) words: Vec<u32>,
    /// Once sorted: which comes when, in the last byte.
    pub(super) order: Vec<u64>,
}

impl Held {
    #[inline]
    pub(super) fn is_empty(&self) -> bool {
        self.draws.is_empty()
    }

    /// Whether those that are here have to go before one with this rule comes.
    #[inline]
    pub(super) fn is_done(&self, rule: u64) -> bool {
        !self.draws.is_empty() && (self.rule != rule || self.draws.len() >= most().max(1))
    }

    /// One more, with the arguments of these programs of its: the values of parameters, and the root constants at one.
    pub(super) fn take<'a>(&mut self, rule: u64, mut draw: Draw, stages: &[StagePlan], value: impl Fn(u32) -> u64, words: impl Fn(u32) -> Option<&'a [u32]>) {
        self.rule = rule;
        let (first, first_word) = (self.arguments.len() as u32, self.words.len() as u32);
        for s in stages {
            let shader = s.raw_srvs.iter().map(|v| v.param).chain(s.root_srvs.iter().map(|v| v.param)).map(|p| (p, Kind::Shader));
            let constants = s.cbvs.iter().map(|v| (v.param, if v.bounded { Kind::Views } else { Kind::Constants })).chain(s.root_cbvs.iter().map(|v| (v.param, Kind::Constants)));
            let views = s.srvs.iter().map(|v| v.param).chain(s.samplers.iter().map(|v| v.param)).map(|p| (p, Kind::Views));
            self.arguments.extend(shader.chain(constants).chain(views).map(|(p, kind)| (p, kind, value(p))));
            match s.words.as_ref().map(|w| w.at) {
                Some(WordsAt::Constants { param }) => {
                    draw.words_at = param;
                    self.words.extend(words(param).unwrap_or_default());
                }
                Some(WordsAt::View { param }) => self.arguments.push((param, Kind::Constants, value(param))),
                None => {}
            }
        }
        draw.arguments = (first, self.arguments.len() as u32);
        draw.words = (first_word, self.words.len() as u32);
        self.draws.push(draw);
    }

    fn same(&self, a: &Draw, b: &Draw) -> bool {
        let arguments = |d: &Draw| &self.arguments[d.arguments.0 as usize..d.arguments.1 as usize];
        let words = |d: &Draw| &self.words[d.words.0 as usize..d.words.1 as usize];
        a.twin == b.twin && a.stencil == b.stencil && a.pixel == b.pixel && words(a) == words(b) && arguments(a) == arguments(b)
    }

    /// Those with the root signature the list has now (`signature`) come first, and of them those with its pipeline (`first`), then the others by who came first; of one
    /// pipeline those with the same stencil value, and of these the ones with the same arguments together.
    pub(super) fn sort(&mut self, first: impl Fn(*const Made) -> bool, signature: usize) {
        let mut order = std::mem::take(&mut self.order);
        order.clear();
        for (i, d) in self.draws.iter().enumerate() {
            let of_twin = self.draws.iter().position(|e| e.twin == d.twin).unwrap_or(i);
            let of_signature = if d.signature == signature { 0 } else { self.draws.iter().position(|e| e.signature == d.signature).unwrap_or(i) as u64 + 1 };
            let of_stencil = (of_twin..i).find(|&j| self.draws[j].twin == d.twin && self.draws[j].stencil == d.stencil).unwrap_or(i);
            let of_same = (of_twin..i).find(|&j| self.same(&self.draws[j], d)).unwrap_or(i);
            let twin = if first(d.twin) { 0 } else { of_twin as u64 + 1 };
            order.push(of_signature << 40 | twin << 24 | (of_stencil as u64) << 16 | (of_same as u64) << 8 | i as u64);
        }
        order.sort_unstable();
        self.order = order;
    }

    pub(super) fn clear(&mut self) {
        self.draws.clear();
        self.arguments.clear();
        self.words.clear();
        self.order.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::super::created::plain;
    use super::*;

    fn solid() -> Graphics {
        let mut g = plain();
        g.depth.DepthEnable = true.into();
        g.depth.DepthWriteMask = D3D12_DEPTH_WRITE_MASK_ALL;
        g.depth.DepthFunc = D3D12_COMPARISON_FUNC_GREATER_EQUAL;
        g.targets.NumRenderTargets = 2;
        g
    }

    #[test]
    fn only_draws_whose_order_nobody_sees_may_change_places() {
        let of = |change: &dyn Fn(&mut Graphics)| {
            let mut g = solid();
            change(&mut g);
            rule(&g)
        };
        let usual = of(&|_| {}).expect("solid ones may");
        // What the rasterizer does is no matter; what is tested or written another way is another rule.
        assert_eq!(of(&|g| g.rasterizer.CullMode = D3D12_CULL_MODE_FRONT), Some(usual));
        for other in [
            of(&|g| g.depth.DepthFunc = D3D12_COMPARISON_FUNC_LESS_EQUAL),
            of(&|g| g.blend.RenderTarget[0].RenderTargetWriteMask = 3),
            of(&|g| g.targets.NumRenderTargets = 1),
        ] {
            assert!(other.is_some_and(|r| r != usual));
        }
        let nobody: [&dyn Fn(&mut Graphics); 6] = [
            &|g| g.depth.DepthEnable = false.into(),
            &|g| g.depth.DepthWriteMask = D3D12_DEPTH_WRITE_MASK_ZERO,
            &|g| g.depth.DepthFunc = D3D12_COMPARISON_FUNC_EQUAL,
            &|g| g.depth.DepthBoundsTestEnable = true.into(),
            &|g| g.blend.RenderTarget[0].BlendEnable = true.into(),
            &|g| g.blend.AlphaToCoverageEnable = true.into(),
        ];
        assert!(nobody.iter().all(|change| of(change).is_none()));
        // A stencil value that is written with the depth is as good; one that is asked for is not.
        let stencil = |func, zfail| {
            of(&|g| {
                g.depth.StencilEnable = true.into();
                g.depth.StencilWriteMask = 0xff;
                let face = D3D12_DEPTH_STENCILOP_DESC { StencilFailOp: D3D12_STENCIL_OP_KEEP, StencilDepthFailOp: zfail, StencilPassOp: D3D12_STENCIL_OP_REPLACE, StencilFunc: func };
                (g.depth.FrontFace, g.depth.BackFace) = (face, face);
            })
        };
        assert!(stencil(D3D12_COMPARISON_FUNC_ALWAYS, D3D12_STENCIL_OP_KEEP).is_some_and(|r| r != usual));
        assert!(stencil(D3D12_COMPARISON_FUNC_EQUAL, D3D12_STENCIL_OP_KEEP).is_none());
        assert!(stencil(D3D12_COMPARISON_FUNC_ALWAYS, D3D12_STENCIL_OP_REPLACE).is_none());
    }

    #[test]
    fn those_of_a_kind_come_together_and_the_kind_at_hand_first() {
        let mut held = Held::default();
        // (Pipelines are only told apart here, never looked into.)
        let twin = |n: usize| std::ptr::without_provenance::<Made>(n);
        // (The first and the third have a signature in common.)
        for (n, value) in [(1, 7u64), (2, 7), (1, 8), (3, 7), (2, 7), (1, 7), (3, 9)] {
            let at = held.arguments.len() as u32;
            held.arguments.push((0, Kind::Shader, value));
            held.draws.push(Draw { arguments: (at, at + 1), ..Draw::new(twin(n), n % 2, None, (16, 0), (0, 0), Groups::Said(1)) });
        }
        let order = |h: &Held| h.order.iter().map(|o| o & 0xff).collect::<Vec<_>>();
        held.sort(|_| false, 9);
        assert_eq!(order(&held), [0, 5, 2, 3, 6, 1, 4]);
        held.sort(|t| t == twin(3), 1);
        assert_eq!(order(&held), [3, 6, 0, 5, 2, 1, 4]);
        // Another stencil value comes behind the first one's, whatever the arguments.
        held.draws[5].stencil = Some(1);
        held.sort(|_| false, 9);
        assert_eq!(order(&held), [0, 2, 5, 3, 6, 1, 4]);
    }
}
