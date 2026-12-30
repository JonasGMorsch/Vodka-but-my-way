import re
R='@WORK@/runners/vodka092/crates/hustler-pc/src/render/'
def ed(f,subs):
    s=open(R+f,encoding='utf8',newline='').read(); nl='\r\n' in s; s=s.replace('\r\n','\n')
    for a,b in subs:
        assert s.count(a)==1,(f,s.count(a),a[:90]); s=s.replace(a,b)
    open(R+f,'w',encoding='utf8',newline='').write(s.replace('\n','\r\n') if nl else s)
ed('layouts.rs',[('''    /// Puts the barriers that wait into the list.
    /// (Whether there were any.)''','''    /// Whether barriers wait for the next call.
    #[inline]
    pub(crate) fn waits(&self) -> bool {
        !self.pending.changes.is_empty() || self.wait != Wait::Nothing
    }

    /// Puts the barriers that wait into the list.
    /// (Whether there were any.)'''),('''        if self.pending.changes.is_empty() && self.wait == Wait::Nothing {
            return false;
        }
        let changes''','''        if !self.waits() {
            return false;
        }
        let changes''')])
ed('programs.rs',[('''    /// Where it stands in the list of those.
    pub(super) whose: u32,
}''','''    /// Where it stands in the list of those.
    pub(super) whose: u32,
    /// Its draws may change places with those of others that have the same number here; none: with nobody's ([`super::sorted::rule`]).
    pub(super) rule: Option<u64>,
}'''),('''                Some(Arc::new(Program { of,''','''                let rule = of.graphics.as_ref().and_then(super::sorted::rule);
                Some(Arc::new(Program { rule, of,''')])
ed('mod.rs',[('mod sizes;\n','mod sizes;\nmod sorted;\n')])
F='recorder.rs'
ed('runs.rs',[('/// Where the card finds a draw\'s number of groups.\npub(super) enum','/// Where the card finds a draw\'s number of groups.\n#[derive(Clone, Copy, Debug)]\npub(super) enum'),('    pub(super) ends: [AtomicU64; ENDS.len()],\n}','    pub(super) ends: [AtomicU64; ENDS.len()],\n    /// Draws that were held back, and how often they were let go ([`super::sorted`]).\n    pub(super) held: AtomicU64,\n    pub(super) let_go: AtomicU64,\n}'),('read from where we cannot say); runs','read from where we cannot say; {} held back, let go {} times); runs'),('            n(&c.nowhere),\n','            n(&c.nowhere),\n            n(&c.held),\n            n(&c.let_go),\n')])
ed(F,[("use super::listing;\n","use super::listing;\nuse super::sorted;\n"),('''const ROW: usize = 2;
''','''const ROW: usize = 2;
/// And which for one that is held back ([`sorted`]).
const HELD: usize = 3;
'''),('    sets: [Set; 3],','    sets: [Set; 4],'),
('''#[derive(Clone, Copy)]
enum Kind {''','''#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {'''),
('''    stretch_open: Flag<bool>,
    /// The buffers''','''    stretch_open: Flag<bool>,
    /// Joined draws the list is not told of yet.
    held: sorted::Held,
    /// The buffers'''),
('''            stretch_open: Flag::new(false),
            windows''','''            stretch_open: Flag::new(false),
            held: sorted::Held::default(),
            windows'''),
('''    fn list(&self) -> std::mem::ManuallyDrop<ID3D12GraphicsCommandList7> {
        // (Whoever wants it puts something in it. A draw knows better: [`Self::draw`].)
        self.end_run(1);
        self.stretch_open.set(false);
        let list''','''    fn list(&mut self) -> std::mem::ManuallyDrop<ID3D12GraphicsCommandList7> {
        // (Whoever wants it puts something in it. A draw knows better: [`Self::draw`].)
        self.let_go();
        self.end_run(1);
        self.stretch_open.set(false);
        self.bare()
    }

    /// The list, for who sees to it themself what the draws before mean for theirs.
    #[inline]
    fn bare(&self) -> std::mem::ManuallyDrop<ID3D12GraphicsCommandList7> {
        let list'''),
('''        self.loose = false;
        let Some(mut open) = self.open.take()''','''        self.loose = false;
        self.let_go();
        let Some(mut open) = self.open.take()'''),
('''        self.crumb(&name);
        if let Some(clock)''','''        self.crumb(&name);
        self.let_go();
        if let Some(clock)'''),
('''            let open = (self.run_open.get(), self.stretch_open.get());
            let list = self.list();
            self.run_open.set(open.0);
            self.stretch_open.set(open.1);
''','''            let list = self.bare();
'''),
('''                self.tally.draws += 1;
                return;
            }
            self.end_run(2);
''','''                self.tally.draws += 1;
                return;
            }
            self.let_go();
            self.end_run(2);
'''),
('''            // SAFETY: descriptors of our own heaps, read during the call.
            unsafe {
                self.end_run(3);''','''            self.let_go();
            // SAFETY: descriptors of our own heaps, read during the call.
            unsafe {
                self.end_run(3);'''),
('''            for stage in &twin.plan.stages[1..] {''','''            // (Where it may change places with its neighbours it is held back with them, and only what it takes is worked out here.)
            let rule = self.may_wait(&twin.plan);
            if rule.is_some() {
                if self.sets[HELD].signature != signature.as_raw() as usize {
                    self.sets[HELD].anew(signature.as_raw() as usize);
                }
                self.into = HELD;
            } else {
                self.let_go();
                self.signed(list, twin, signature);
            }
            for stage in &twin.plan.stages[1..] {'''),
('''            if self.sets[0].signature != signature.as_raw() as usize {
                self.sets[0].anew(signature.as_raw() as usize);
                self.end_run(5);
                list.SetGraphicsRootSignature(signature);
            }
            if let Some(param) = twin.plan.system
                && !self.sets[0].system
            {
                self.sets[0].system = true;
                self.set(list, 0, param, Kind::Views, r.views.card(SYSTEM).ptr);
            }
''',''),
('''            // (What both programs read is known now, and so what has to be waited for.)
            if self.tracker.emit(list) {
                self.end_run(6);
                self.stretch_open.set(false);
            }
            if !self.stretch''','''            self.into = 0;
            // (What both programs read is known now, and so what has to be waited for: by this draw, not by those held back before it.)
            if self.tracker.waits() {
                self.let_go();
                self.tracker.emit(list);
                self.end_run(6);
                self.stretch_open.set(false);
            }
            let (at, to) = self.room(u64::from(rows.row), 16);
            to.copy_from_nonoverlapping(row.as_ptr(), rows.row as usize / 4);
            let draw = sorted::Draw::new(Arc::as_ptr(twin), rows.row, at, groups);
            if let Some(rule) = rule {
                if self.held.is_done(rule) {
                    self.let_go();
                }
                let set = &self.sets[HELD];
                let words = |param| set.blocks.iter().position(|b| b.0 == param).map(|n| &set.words[n][..set.blocks[n].1 as usize]);
                self.held.take(rule, draw, &twin.plan.stages[1..], |param| set.values[param as usize], words);
                return true;
            }
            self.draw_joined(list, &draw);
        }
        true
    }

    /// Whether a draw with this plan may wait for others and change places with them: its rule.
    #[inline]
    fn may_wait(&self, plan: &Plan) -> Option<u64> {
        if sorted::most() == 0 {
            return None;
        }
        let rule = self.program.as_ref().and_then(|(_, p)| p.rule)?;
        sorted::only_reads(plan).then_some(rule)
    }

    /// Tells the list of the draws held back, those of one pipeline together. Whatever else goes into the list, and whatever changes what they are drawn
    /// with beside their pipelines and arguments, has this done first.
    #[inline]
    fn let_go(&mut self) {
        if !self.held.is_empty() {
            self.let_all_go();
        }
    }

    fn let_all_go(&mut self) {
        let mut held = std::mem::take(&mut self.held);
        let list = self.bare();
        let now = self.state;
        // SAFETY: twins live as long as the pipelines do.
        held.sort(|twin| unsafe { (*twin).state() }.is_some_and(|s| s.as_raw() as usize == now));
        for &n in &held.order {
            let d = &held.draws[n as usize & 0xff];
            // SAFETY: twins live as long as the pipelines do; the list is the one that was open when the draw came ([`Self::end`]); arguments for the twin's own
            // root signature, worked out for it.
            unsafe {
                let twin = &*d.twin;
                let Some(signature) = twin.signature.as_ref() else { continue };
                self.signed(&list, twin, signature);
                for &(param, kind, value) in &held.arguments[d.arguments.0 as usize..d.arguments.1 as usize] {
                    self.set(&list, 0, param, kind, value);
                }
                let words = &held.words[d.words.0 as usize..d.words.1 as usize];
                if !words.is_empty() && !self.sets[0].has(d.words_at, words) {
                    self.end_run(10);
                    list.SetGraphicsRoot32BitConstants(d.words_at, words.len() as u32, words.as_ptr().cast(), 0);
                }
                self.draw_joined(&list, d);
            }
        }
        let c = &self.shared().joined.counts;
        c.held.fetch_add(held.draws.len() as u64, Relaxed);
        c.let_go.fetch_add(1, Relaxed);
        held.clear();
        self.held = held;
    }

    /// The root signature of a joined draw, and what a frame has once.
    ///
    /// # Safety
    /// A list of ours, and the twin's own signature.
    unsafe fn signed(&mut self, list: &ID3D12GraphicsCommandList7, twin: &Made, signature: &ID3D12RootSignature) {
        if self.sets[0].signature != signature.as_raw() as usize {
            self.sets[0].anew(signature.as_raw() as usize);
            self.end_run(5);
            // SAFETY: the caller's.
            unsafe { list.SetGraphicsRootSignature(signature) };
        }
        if let Some(param) = twin.plan.system
            && !self.sets[0].system
        {
            self.sets[0].system = true;
            let value = self.shared().views.card(SYSTEM).ptr;
            self.set(list, 0, param, Kind::Views, value);
        }
    }

    /// A draw whose arguments are set goes into the run that is open, or begins one.
    ///
    /// # Safety
    /// See [`Self::draw`]; its row is written, and what it reads was waited for.
    unsafe fn draw_joined(&mut self, list: &ID3D12GraphicsCommandList7, d: &sorted::Draw) {
        let r = self.shared();
        // SAFETY: the caller's; twins live as long as the pipelines do.
        unsafe {
            let twin = &*d.twin;
            let whose = d.twin as usize;
            let (Some(state), Some(param)) = (twin.state(), twin.plan.stages[0].run) else { return };
            if !self.stretch'''),
('self.at_run.fits(Arc::as_ptr(twin) as usize)) {','self.at_run.fits(whose)) {'),
('''            let (whose, bytes) = (Arc::as_ptr(twin) as usize, u64::from(rows.row));
''',''),
('''                let at = self.at_run.run(whose, rows.row, head);
                let (Some(room), Some(param)) = (self.at_run.room.as_ref(), twin.plan.stages[0].run) else { return false };
''','''                let at = self.at_run.run(whose, d.row, head);
                let Some(room) = self.at_run.room.as_ref() else { return };
'''),
('''            let (at, to) = self.room(bytes, 16);
            to.copy_from_nonoverlapping(row.as_ptr(), rows.row as usize / 4);
            self.at_run.draw(at, groups);
            r.joined.counts.draws.fetch_add(1, Relaxed);
        }
        true
    }''','''            self.at_run.draw(d.at, d.groups);
            r.joined.counts.draws.fetch_add(1, Relaxed);
        }
    }'''),
('''            let (Some(state), Some(signature)) = (twin.state(), twin.signature.as_ref()) else { return false };
            // (''','''            let (Some(_), Some(signature)) = (twin.state(), twin.signature.as_ref()) else { return false };
            // ('''),
('''        *was = value;
        if to == ROW {
            return;
        }''','''        *was = value;
        if to >= ROW {
            return;
        }'''),
('''                    if self.sets[to].has(param, words) {
                        return;
                    }''','''                    if self.sets[to].has(param, words) || to == HELD {
                        return;
                    }'''),
])
s=open(R+F,encoding='utf8',newline='').read(); n=s.count('self.end_run(4);'); s=s.replace('self.end_run(4);','self.let_go();\n                self.end_run(4);'); assert n==5; open(R+F,'w',encoding='utf8',newline='').write(s)
