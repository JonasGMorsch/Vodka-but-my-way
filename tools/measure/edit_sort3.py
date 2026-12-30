R='@WORK@/runners/vodka092/crates/hustler-pc/src/render/'
def ed(f,subs):
    s=open(R+f,encoding='utf8',newline='').read(); nl='\r\n' in s; s=s.replace('\r\n','\n')
    for a,b in subs:
        assert s.count(a)==1,(f,s.count(a),a[:90]); s=s.replace(a,b)
    open(R+f,'w',encoding='utf8',newline='').write(s.replace('\n','\r\n') if nl else s)
ed('runs.rs',[('ENDS: [&str; 11]','ENDS: [&str; 12]'),('"other words for it"]','"other words for it", "another stencil value"]')])
ed('programs.rs',[('''    pub(super) rule: Option<u64>,
}''','''    pub(super) rule: Option<u64>,
    /// Whether it asks for the stencil or writes it: else the value set for that is no matter.
    pub(super) stencil: bool,
}'''),('''Some(Arc::new(Program { rule, of,''','''let stencil = of.graphics.as_ref().is_some_and(|g| g.depth.StencilEnable.as_bool());
                Some(Arc::new(Program { rule, stencil, of,''')])
ed('recorder.rs',[('''            if self.fixed.stencil != Some(stencil) {
                self.fixed.stencil = Some(stencil);
                self.let_go();
                self.end_run(4);
                list.OMSetStencilRef(stencil & 0xff);
            }
''','''            // (One for a mesh draw goes with the draw: it may be held back.)
            let mesh = matches!(work, Work::Groups { .. } | Work::Indirect { kind: 3, .. });
            self.stencil = (!mesh || self.program.as_ref().is_none_or(|(_, p)| p.stencil)).then_some(stencil & 0xff);
            if !mesh {
                self.let_go();
                self.set_stencil(list, self.stencil);
            }
'''),('''    /// The viewport, scissor, factors, vertex''','''    /// The value the stencil is compared with or set to; none: it is no matter.
    #[inline]
    fn set_stencil(&mut self, list: &ID3D12GraphicsCommandList7, value: Option<u32>) {
        if let Some(value) = value
            && self.fixed.stencil != Some(value)
        {
            self.fixed.stencil = Some(value);
            self.end_run(11);
            // SAFETY: a plain setting on a list of ours.
            unsafe { list.OMSetStencilRef(value) };
        }
    }

    /// The viewport, scissor, factors, vertex'''),
('''            self.let_go();
            self.end_run(2);
''','''            self.let_go();
            self.end_run(2);
            self.set_stencil(&list, self.stencil);
'''),
('''                self.let_go();
                self.signed(list, twin, signature);
''','''                self.let_go();
                self.set_stencil(list, self.stencil);
                self.signed(list, twin, signature);
'''),
('sorted::Draw::new(Arc::as_ptr(twin), rows.row, at, groups)','sorted::Draw::new(Arc::as_ptr(twin), signature.as_raw() as usize, self.stencil, (rows.row, at), groups)'),
('.is_some_and(|s| s.as_raw() as usize == now));','.is_some_and(|s| s.as_raw() as usize == now), self.sets[0].signature);'),
('''                self.signed(&list, twin, signature);
                for &(param''','''                self.set_stencil(&list, d.stencil);
                self.signed(&list, twin, signature);
                for &(param'''),
('''    targets_set: Option<(u32, [usize; 9], u32)>,
''','''    targets_set: Option<(u32, [usize; 9], u32)>,
    /// The value for the stencil of the draw at hand ([`Self::set_stencil`]).
    stencil: Option<u32>,
'''),('            targets_set: None,\n            bound','            targets_set: None,\n            stencil: None,\n            bound'),
])
ed('sorted.rs',[('''    pub(super) twin: *const Made,
    /// The bytes''','''    pub(super) twin: *const Made,
    /// Its root signature, and the value for the stencil if that is any matter.
    pub(super) signature: usize,
    pub(super) stencil: Option<u32>,
    /// The bytes'''),
('new(twin: *const Made, row: u32, at: u64, groups: Groups) -> Draw {\n        Draw { twin,','new(twin: *const Made, signature: usize, stencil: Option<u32>, (row, at): (u32, u64), groups: Groups) -> Draw {\n        Draw { twin, signature, stencil,'),
('    pub(super) order: Vec<u32>,','    pub(super) order: Vec<u64>,'),
('''        a.twin == b.twin && words''','''        a.twin == b.twin && a.stencil == b.stencil && words'''),
('''    /// Those with the pipeline the list has now (`first`) come first, then the others by who came first; of one pipeline those with the same arguments together.
    pub(super) fn sort(&mut self, first: impl Fn(*const Made) -> bool) {''','''    /// Those with the root signature the list has now (`signature`) come first, and of them those with its pipeline (`first`), then the others by who came first; of one
    /// pipeline those with the same stencil value, and of these the ones with the same arguments together.
    pub(super) fn sort(&mut self, first: impl Fn(*const Made) -> bool, signature: usize) {'''),
('''            let of_same =''','''            let of_signature = if d.signature == signature { 0 } else { self.draws.iter().position(|e| e.signature == d.signature).unwrap_or(i) as u64 + 1 };
            let of_stencil = (of_twin..i).find(|&j| self.draws[j].twin == d.twin && self.draws[j].stencil == d.stencil).unwrap_or(i);
            let of_same ='''),
('of_twin as u32 + 1 };\n            order.push(twin << 16 | (of_same as u32) << 8 | i as u32);','of_twin as u64 + 1 };\n            order.push(of_signature << 40 | twin << 24 | (of_stencil as u64) << 16 | (of_same as u64) << 8 | i as u64);'),
('''        for (n, value) in [(1, 7u64), (2, 7), (1, 8), (3, 7), (2, 7), (1, 7), (3, 9)] {''','''        // (The first and the third have a signature in common.)
        for (n, value) in [(1, 7u64), (2, 7), (1, 8), (3, 7), (2, 7), (1, 7), (3, 9)] {'''),
('Draw::new(twin(n), 16, 0, Groups::Said(1))','Draw::new(twin(n), n % 2, None, (16, 0), Groups::Said(1))'),
('''        held.sort(|_| false);
        assert_eq!(order(&held), [0, 5, 2, 1, 4, 3, 6]);
        held.sort(|t| t == twin(3));
        assert_eq!(order(&held), [3, 6, 0, 5, 2, 1, 4]);''','''        held.sort(|_| false, 9);
        assert_eq!(order(&held), [0, 5, 2, 3, 6, 1, 4]);
        held.sort(|t| t == twin(3), 1);
        assert_eq!(order(&held), [3, 6, 0, 5, 2, 1, 4]);
        // Another stencil value comes behind the first one's, whatever the arguments.
        held.draws[5].stencil = Some(1);
        held.sort(|_| false, 9);
        assert_eq!(order(&held), [0, 2, 5, 3, 6, 1, 4]);'''),
])
# the card test: stencil values by draw, two pipelines
ed('recorder_tests.rs',[('''            d.set(constants, [row, red + i, z, 0, 100 + i / 2 % 2]);''','''            d.set(at::STENCIL, i % 3);
            d.set(constants, [row, red + i, z, 0, 100 + i / 2 % 2]);''')])
