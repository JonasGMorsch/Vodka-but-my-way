R='@WORK@/runners/vodka092/crates/hustler-pc/src/render/'
def ed(f,subs):
    s=open(R+f,encoding='utf8',newline='').read(); nl='\r\n' in s; s=s.replace('\r\n','\n')
    for a,b in subs:
        assert s.count(a)==1,(f,s.count(a),a[:90]); s=s.replace(a,b)
    open(R+f,'w',encoding='utf8',newline='').write(s.replace('\n','\r\n') if nl else s)
ed('targets.rs',[('''    /// By the handle of the engine's view.
    known: [Map<u64, Target>; 2],
}''','''    /// By the handle of the engine's view.
    known: [Map<u64, Target>; 2],
    /// How often a heap began anew: until then a slot shows what it showed.
    pub(crate) round: u32,
}'''),('            known: Default::default(),\n','            known: Default::default(),\n            round: 0,\n'),('                heap.next = 0;\n','                heap.next = 0;\n                self.round += 1;\n')])
ed('recorder.rs',[('''    targets_of: Option<([usize; 9], u32)>,
''','''    targets_of: Option<([usize; 9], u32)>,
    /// Those the list has: the heaps' round, their slots and how many are colours. (The engine says that they changed with nearly every change of a pipeline.)
    targets_set: Option<(u32, [usize; 9], u32)>,
'''),('            targets_of: None,\n','            targets_of: None,\n            targets_set: None,\n'),
('''        self.targets_of = None;
        self.runs.clear();''','''        self.targets_of = None;
        self.targets_set = None;
        self.runs.clear();'''),
('''            self.let_go();
            // SAFETY: descriptors of our own heaps, read during the call.
            unsafe {
                self.end_run(3);
                list.OMSetRenderTargets(colours, (colours != 0).then_some(handles.as_ptr()), false, depth.as_ref().map(std::ptr::from_ref));
            }
''','''            let mut slots = [0; 9];
            handles.iter().zip(&mut slots).for_each(|(h, s)| *s = h.ptr);
            slots[8] = depth.map_or(0, |h| h.ptr);
            let set = Some((self.targets.round, slots, colours));
            if self.targets_set != set {
                self.targets_set = set;
                self.let_go();
                self.end_run(3);
                // SAFETY: descriptors of our own heaps, read during the call.
                unsafe { list.OMSetRenderTargets(colours, (colours != 0).then_some(handles.as_ptr()), false, depth.as_ref().map(std::ptr::from_ref)) };
            }
''')])
ed('recorder_tests.rs',[('words(&[1, 1, 7, 0, 0xffff, 1, 1, 1, 8, 1, 1, 1, 8, 1, 0])','words(&[1, 1, 7, 0, 0xffff, 1, 1, 1, 8, 1, 1, 1, 8, 0, 0])')])
