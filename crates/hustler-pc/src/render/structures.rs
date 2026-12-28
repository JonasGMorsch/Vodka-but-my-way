//! The recorder's part of [`super::super::rays`]: structures are built, brought up to date, made smaller, and bound.
use super::super::rays::{self, ALLOW_COMPACTION, ALLOW_UPDATE, Built, Geometry, Inputs, NOWHERE, PACKED_HEAD, Program as Step, SMALL_HEAD, TOP, Word};
use super::super::records;
use super::*;

/// Room for builds to work in, at first. A build that needs more gets it.
const BENCH: u64 = 32 << 20;
/// Threads of a group of our programs, and what one thread of the unpacking of triangles does.
const THREADS: u32 = 64;
const TRIANGLES_A_THREAD: u32 = 2;

/// Memory of the card's for what lies between the engine's data and a structure: unpacked triangles and corners, the builder's own notes, and
/// the sizes structures can be made smaller to. What one build wrote there is of no use to the next.
pub(super) struct Bench {
    buffer: ID3D12Resource,
    va: u64,
    bytes: u64,
    used: u64,
}

/// The lists of instances of structures that are built beside the graphics queue, as they were when the engine asked for them. It writes over them right behind
/// the build (969c1cef8b783b39, `CS_InstanceRotationFixup`, puts a packed rotation in place of each instance's), which the build does not wait for: 12/27/2026, a
/// written-down frame. What is here is written on the graphics queue in its turn, and read on the other.
pub(super) struct Kept {
    buffer: ID3D12Resource,
    va: u64,
    used: u64,
    /// Of the call that goes on: where the engine has each, and where it is here.
    these: Vec<(u64, u64)>,
}

impl Kept {
    /// (A frame has 5,200 instances of 64 bytes; the queues are never two frames apart, for the graphics queue waits in front of its rays.)
    const BYTES: u64 = 8 << 20;
}

/// `LARP_PC_RAYS_EARLY=0` (live): every structure waits for all the graphics queue had before it, also what [`Recorder::needs_nothing`]. (With it that queue stands still for
/// 0.17 ms of a frame at 3840x2160, 12/27, session q16; before 0.6.)
pub(super) static EARLY: Live = Live::new("LARP_PC_RAYS_EARLY");

/// `LARP_PC_RAYS_EARLY_CHECK=1` (a tool): what [`Recorder::needs_nothing`] is looked at when its build is recorded and three frames later, in the title's memory and in the
/// card's: does the card have all of it by then, and who changes it after that? Samples of 64 bytes, for the processor reads the card's memory slowly.
struct Later {
    at: u64,
    len: u64,
    frame: u64,
    then: [u64; 2],
}

static LATER: Mutex<(Vec<Later>, [u64; 7])> = Mutex::new((Vec::new(), [0; 7]));

fn look_later<'a>(r: &Renderer, jobs: impl Iterator<Item = &'a Job>) {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if !*ON.get_or_init(|| std::env::var("LARP_PC_RAYS_EARLY_CHECK").is_ok_and(|v| v.trim() == "1")) {
        return;
    }
    // (The card's memory lies in pieces of 64 KiB for the processor: each sample is looked for by itself, inside one.)
    let both = |at: u64, len: u64| -> Option<[u64; 2]> {
        let (n, mut sums) = (len.div_ceil(64).min(12), [0xcbf2_9ce4_8422_2325u64; 2]);
        for i in 0..n {
            let from = (at + if n < 2 { 0 } else { (len - 64) / (n - 1) * i }).next_multiple_of(4);
            let bytes = 64.min(at + len - from).min((from | 0xffff) + 1 - from) as usize;
            let mut words = [[0u8; 64]; 2];
            if !crate::render::files::copied(from, &mut words[0][..bytes]) {
                return None;
            }
            // SAFETY: inside a piece of memory of the card's.
            unsafe { std::ptr::copy_nonoverlapping(r.space.pointer(from)?, words[1].as_mut_ptr(), bytes) };
            for (sum, words) in sums.iter_mut().zip(&words) {
                words.iter().for_each(|b| *sum = (*sum ^ u64::from(*b)).wrapping_mul(0x100_0000_01b3));
            }
        }
        Some(sums)
    };
    let (mut l, now) = (LATER.lock().unwrap_or_else(|e| e.into_inner()), r.space.frames());
    for job in jobs {
        // SAFETY: geometry the engine has described, while its call lasts.
        for g in unsafe { job.of.geometries() } {
            let [numbers, corners] = g.bytes();
            for (at, len) in [(g.corners_at(), corners), (g.numbers_at(), if g.counts().0 == 0 { 0 } else { numbers })] {
                let at = r.space.title_address(at);
                if len < 64 {
                    continue;
                }
                match both(at, len) {
                    Some(then) => l.0.push(Later { at, len, frame: now, then }),
                    None => l.1[6] += 1,
                }
            }
        }
    }
    let (list, counts) = &mut *l;
    list.retain(|w| {
        if now < w.frame + 3 {
            return true;
        }
        let Some(is) = both(w.at, w.len) else {
            counts[5] += 1;
            return false;
        };
        let missing = w.then[0] != w.then[1];
        let kind = match (missing, is[1] != w.then[1], is[0] != w.then[0]) {
            (false, false, _) => 0,
            (true, false, _) => 1,
            (true, true, false) => 2,
            (true, true, true) => 3,
            (false, true, _) => 4,
        };
        counts[kind] += 1;
        if kind != 0 && counts[kind] <= 6 {
            tracing::info!("early structures: {:#x} +{:#x}, kind {kind}: title {:x} -> {:x}, card {:x} -> {:x}", w.at, w.len, w.then[0], is[0], w.then[1], is[1]);
        }
        false
    });
    if counts.iter().sum::<u64>() / 20_000 != (counts.iter().sum::<u64>().saturating_sub(300)) / 20_000 {
        tracing::info!(
            "early structures: of what they are made of, {} the card had and nothing changed; {} it had otherwise than the title and still has; {} came to it later, {} with the title's \
             changed too; {} it had and has something else now; {} is gone by now, {} could not be looked at",
            counts[0], counts[1], counts[2], counts[3], counts[4], counts[5], counts[6]
        );
    }
}

/// A structure the engine wants built.
#[derive(Clone, Copy)]
struct Job {
    of: Inputs,
    to: u64,
    /// It is there already and its corners moved.
    again: bool,
    /// The engine's buffer that takes the size it can be made smaller to (0: none).
    size_to: usize,
    of_file: bool,
}

/// One of our programs, with what it reads and writes.
struct Run {
    step: Step,
    words: Vec<u32>,
    from: [u64; 2],
    to: u64,
    /// The second thing it writes, if it does.
    beside: u64,
    groups: u32,
}

/// Builds that can run beside each other, and what has to run before them.
#[derive(Default)]
struct Batch {
    unpacking: Vec<Run>,
    /// What reads the same as the builds.
    beside: Vec<Run>,
    builds: Vec<Build>,
}

struct Build {
    to: u64,
    of: Inputs,
    /// What it is built with ([`Rays::chosen`]).
    flags: u32,
    again: bool,
    /// Instances, where they are on the card.
    instances: u64,
    geometries: Vec<D3D12_RAYTRACING_GEOMETRY_DESC>,
    notes: u64,
    /// Where on the bench its smaller size goes, and the engine's buffer for that.
    size: Option<(u64, usize)>,
    /// What the card writes behind it: that there is something now, for whoever builds with it.
    says: Option<Word>,
}

/// Has the card write words behind builds, before anything reads them.
fn write(list: &ID3D12GraphicsCommandList7, words: impl Iterator<Item = Word>) {
    let all: Vec<_> = words.map(|(at, word)| D3D12_WRITEBUFFERIMMEDIATE_PARAMETER { Dest: at, Value: word }).collect();
    if !all.is_empty() {
        // SAFETY: the caller's list, and words of buffers that live as long as the renderer.
        unsafe { list.WriteBufferImmediate(all.len() as u32, all.as_ptr(), None) };
        rays::barrier(list);
    }
}

/// An address on the card as our programs take one: on 16 bytes, and what is left of it.
fn split(va: u64) -> (u64, u32) {
    (va & !15, (va & 15) as u32)
}

impl Recorder {
    /// The engine builds structures: for each its record (its sizes, the buffer for its smaller size, what it is made of), where it goes, and
    /// whether it is there already (empty: none of them).
    ///
    /// # Safety
    /// As [`Recorder::begin`]; records of the engine's.
    pub(crate) unsafe fn build(&mut self, records: &[usize], to: &[u64], again: &[u8]) {
        let job = |(i, (&record, &to)): (usize, (&usize, &u64))| {
            let again = again.get(i).is_some_and(|&a| a != 0);
            // SAFETY: the caller's.
            let (of, size_to) = unsafe { (get::<Inputs>(record + 0x28), get::<usize>(record + 0x20)) };
            let small = !again && of.kind != TOP && of.flags & ALLOW_COMPACTION != 0;
            Job { of, to, again, size_to: if small { size_to } else { 0 }, of_file: false }
        };
        let jobs: Vec<Job> = records.iter().zip(to).enumerate().map(job).collect();
        // SAFETY: the caller's.
        unsafe { self.structures(&jobs) };
    }

    /// The engine unpacks structures of the game's files: they are built out of the geometry that came with them.
    ///
    /// # Safety
    /// As [`Self::build`].
    pub(crate) unsafe fn unpack(&mut self, to: &[u64], records: &[usize]) {
        let known = records.iter().zip(to).filter(|(record, to)| **record != 0 && **to != 0);
        // SAFETY: the caller's.
        let jobs: Vec<Job> =
            known.map(|(&record, &to)| Job { of: unsafe { get(record + 0x28) }, to, again: false, size_to: 0, of_file: true }).collect();
        // SAFETY: the caller's.
        unsafe { self.structures(&jobs) };
    }

    /// The engine makes structures smaller: from where, to where.
    ///
    /// # Safety
    /// As [`Recorder::begin`].
    pub(crate) unsafe fn make_small(&mut self, from: &[u64], to: &[u64]) {
        // SAFETY: the caller's, all the way down.
        unsafe {
            if from.is_empty() || !self.shared().rays.on() || !self.begin_beside(&[]) {
                return;
            }
            let r = self.shared();
            let mut list = self.list();
            self.mark(clock::SMALLER, || "structures for rays, made smaller".into());
            clock::MADE[5].fetch_add(1, Relaxed);
            self.tracker.memory();
            self.tracker.emit(&list);
            let mut words = Vec::new();
            for (&from, &to) in from.iter().zip(to) {
                let (Some((_, Some(source))), Some((room, _))) = (r.rays.at(from), r.rays.at(to)) else {
                    r.why("a structure to be made smaller that was never built, or has no memory of ours");
                    continue;
                };
                if source.flags & ALLOW_COMPACTION == 0 || source.small {
                    r.why("a structure to be made smaller that was not built for it");
                    self.structures(&[Job { of: Inputs::of_nothing(), to, again: false, size_to: 0, of_file: false }]);
                    // (That may have ended the list.)
                    if !self.begin_beside(&[]) {
                        return;
                    }
                    list = self.list();
                    continue;
                }
                debug_assert!(room != 0);
                list.CopyRaytracingAccelerationStructure(to, from, D3D12_RAYTRACING_ACCELERATION_STRUCTURE_COPY_MODE_COMPACT);
                words.extend(r.rays.made_small(from, to));
                r.rays.counts.made_small.fetch_add(1, Relaxed);
            }
            rays::barrier(&list);
            write(&list, words.into_iter());
            self.tracker.memory();
            self.worked = true;
            self.other = false;
        }
    }

    /// Begins a list for work on structures alone: on the queue beside the engine's, if there is one, with everything before it in one that ends here. That
    /// queue goes on when the graphics queue is through with what it had until now; the graphics queue draws on, and waits for it in front of the first list
    /// with rays in it. The instances `jobs` are made of are kept as they are now ([`Kept`]). (On an RX 6800 the builds take 2 ms of a frame, between skinning and the shadow maps, some twenty lists before the first ray.) Whoever
    /// calls it sets [`Self::other`] back.
    ///
    /// # Safety
    /// As [`Recorder::begin`].
    unsafe fn begin_beside(&mut self, jobs: &[Job]) -> bool {
        // SAFETY: the caller's.
        unsafe {
            if self.compute_queue || !self.shared().lists.beside() {
                let begun = self.begin();
                if begun {
                    self.barriers();
                    self.wants_rays();
                }
                return begun;
            }
            if let Some(kept) = &mut self.kept {
                kept.these.clear();
            }
            let instances = |j: &&Job| j.of.kind == TOP && j.of.count != 0;
            if self.open.as_ref().is_none_or(|o| !o.beside) || jobs.iter().any(|j| instances(&j)) {
                self.other = false;
                if !self.begin() {
                    return false;
                }
                // (What went before is waited for by the signal behind it, whether this list has anything in it or not.)
                self.barriers();
                for job in jobs.iter().filter(instances) {
                    if let Err(why) = self.keep(job.of.at, 64 * u64::from(job.of.count)) {
                        self.r.why(&why);
                    }
                }
                self.end();
            }
            self.other = true;
            let begun = self.begin();
            self.other = begun;
            begun
        }
    }

    /// Has the graphics queue copy a list of instances to where the queue beside it finds it ([`Kept`]).
    unsafe fn keep(&mut self, engines: u64, bytes: u64) -> Result<(), String> {
        let r = self.shared();
        if self.on_card(engines, bytes) == 0 {
            return Ok(());
        }
        if self.kept.is_none() {
            let buffer = rays::own_buffer(&r.device, Kept::BYTES)?;
            // SAFETY: a plain question.
            let va = unsafe { buffer.GetGPUVirtualAddress() };
            self.kept = Some(Kept { buffer, va, used: 0, these: Vec::new() });
        }
        let list = self.list();
        self.tracker.emit(&list);
        let kept = self.kept.as_mut().expect("just made");
        if bytes > Kept::BYTES {
            return Err("more instances than there is room to keep".into());
        }
        let at = if kept.used + bytes > Kept::BYTES { 0 } else { kept.used };
        kept.used = (at + bytes).next_multiple_of(256);
        kept.these.push((engines, kept.va + at));
        let (mut from, mut to, mut left) = (r.space.title_address(engines), at, bytes);
        while left != 0 {
            let (buffer, place) = r.space.place_of_any(from).ok_or("instances outside the title's space")?;
            let run = r.space.run(from, left);
            // SAFETY: the caller's list; runs inside live buffers.
            unsafe { list.CopyBufferRegion(&kept.buffer, to, buffer, place, run) };
            (from, to, left) = (from + run, to + run, left - run);
        }
        self.worked = true;
        // (Whoever writes there next on this queue waits for the copy.)
        self.tracker.copies();
        Ok(())
    }

    /// The list that is open reads structures or what lies beside them.
    #[inline]
    pub(super) fn wants_rays(&mut self) {
        if let Some(open) = &mut self.open {
            open.rays = true;
        }
    }

    /// The structure an entry of a table names. Where there is none to send rays through ([`Rays::traced`](rays::Rays::traced)) it is one with nothing in it.
    ///
    /// # Safety
    /// As [`Recorder::begin`].
    pub(super) unsafe fn structure_of(&mut self, n: usize, i: usize, entry: u32) -> u64 {
        let r = self.shared();
        // SAFETY: the caller's.
        let Some(at) = (unsafe { self.structure_named(n, i, entry) }) else { return r.rays.nothing };
        match r.rays.traced(at) {
            Ok(()) => at,
            Err(why) => {
                if r.rays.on() {
                    r.why_of(why, || format!("{at:#x}"));
                }
                r.rays.nothing
            }
        }
    }

    /// Whether a program of `plan` would trace a structure that is named but that rays may not go through: nobody built it, or what it names is gone. (Where none
    /// is named it gets the empty one. 3592426e3e9142d8, `Primary_GatherVBuffer_WithFar`, never comes back from that one on Radeon cards.)
    ///
    /// # Safety
    /// As [`Recorder::begin`].
    pub(super) unsafe fn traces_unbuilt(&mut self, n: usize, roots: &Roots, plan: &Plan) -> bool {
        let r = self.shared();
        for v in plan.stages.iter().flat_map(|s| &s.structures) {
            // SAFETY: the caller's.
            let Some(at) = roots.table_at(v.slot).and_then(|i| unsafe { self.structure_named(n, i, v.entry) }) else {
                self.says_empty();
                continue;
            };
            if let Err(why) = r.rays.traced(at) {
                r.why_of("work left out: rays may not go through its structure", || format!("{at:#x}, {why}"));
                return true;
            }
        }
        false
    }

    /// Says once of each program that it traces the empty structure, because the engine names none: if the card stops in one, the log has its name.
    fn says_empty(&self) {
        static SAID: Mutex<Vec<String>> = Mutex::new(Vec::new());
        let Some(names) = self.program.as_ref().map(|(_, p)| p.names()) else { return };
        let mut said = SAID.lock().unwrap_or_else(|e| e.into_inner());
        if !said.contains(&names) {
            tracing::info!(%names, "PC renderer: rays into the empty structure, the engine names none");
            said.push(names);
        }
    }

    /// The address in the record there, whether something is built at it or not.
    ///
    /// # Safety
    /// As [`Recorder::begin`].
    pub(super) unsafe fn structure_named(&mut self, n: usize, i: usize, entry: u32) -> Option<u64> {
        // SAFETY: the caller's; a record of ours has eight words.
        let at = unsafe {
            let record = self.cell(n, i, entry).record;
            if record == 0 { None } else { records::structure_of(&get::<records::Words>(record as usize)) }
        };
        at.filter(|&at| at != 0)
    }

    unsafe fn structures(&mut self, jobs: &[Job]) {
        // SAFETY: the caller's, all the way down.
        unsafe {
            if self.compute_queue || !self.shared().lists.beside() || EARLY.get() == Some(0) {
                look_later(self.shared(), jobs.iter().filter(|j| self.needs_nothing(j)));
                return self.structures_of(jobs, false);
            }
            let (early, others): (Vec<Job>, Vec<Job>) = jobs.iter().copied().partition(|j| self.needs_nothing(j));
            self.structures_of(&early, true);
            self.structures_of(&others, false);
        }
    }

    /// A structure that is new and made of nothing but what the processor alone fills: the card need not have done anything of this frame before it is built.
    /// (Two in three are, with most of the triangles, in frames in which much is new: up to 8 ms of building. Skinned ones and those of instances are not.)
    unsafe fn needs_nothing(&self, job: &Job) -> bool {
        let r = self.shared();
        if job.of.kind == TOP || job.again || !matches!(r.rays.at(job.to), Some((_, None))) {
            return false;
        }
        // SAFETY: the caller's: geometry the engine has described.
        let all = unsafe { job.of.geometries() };
        let fillers = r.space.fillers();
        let alone = |at: u64, len: u64| len == 0 || fillers.processor_alone(r.space.title_address(at), len);
        !all.is_empty()
            && all.iter().all(|g| {
                let ([numbers, corners], head) = (g.bytes(), if g.small() { SMALL_HEAD } else { 0 });
                alone(g.corners_at() - head, head + corners) && (g.counts().0 == 0 || alone(g.numbers_at(), numbers))
            })
    }

    /// Builds them, `early`: in a list that does not wait for the graphics queue.
    unsafe fn structures_of(&mut self, jobs: &[Job], early: bool) {
        // SAFETY: the caller's, all the way down.
        unsafe {
            if early && !jobs.is_empty() && self.open.as_ref().is_some_and(|o| o.beside) {
                // (That one has what waits for the graphics queue in it: skinned ones, of the call before. 12/27, q13 and q14: they were built before their skinning.)
                self.end();
            }
            if jobs.is_empty() || !self.shared().rays.on() || !self.begin_beside(jobs) {
                return;
            }
            if early && let Some(open) = &mut self.open {
                open.early = true;
                clock::MADE[6].fetch_add(jobs.len() as u64, Relaxed);
            }
            let r = self.shared();
            let mut batch = Batch::default();
            for job in jobs {
                if let Err(why) = self.prepare(&mut batch, job) {
                    r.why(&why);
                    // Rays may come to it nevertheless: then there is nothing in it.
                    if let Some((room, None)) = r.rays.at(job.to)
                        && room >= r.rays.least
                        && job.of.count != 0
                    {
                        // (Of the kind the engine wanted: rays are not sent through one of the other.)
                        let mut nothing = Inputs::of_nothing();
                        nothing.kind = job.of.kind;
                        let _ = self.prepare(&mut batch, &Job { of: nothing, to: job.to, again: false, size_to: 0, of_file: false });
                    }
                }
            }
            self.finish(&mut batch);
            if early {
                // (What comes next may need more.)
                self.end();
            }
            self.other = false;
            if listing::rays() {
                for job in jobs.iter().filter(|j| j.of.kind == TOP) {
                    let mut instances = vec![0u8; 64 * job.of.count as usize];
                    if r.space.read(r.space.title_address(job.of.at), instances.as_mut_ptr(), instances.len() as u64) {
                        listing::lay(format!("-top-{:x}.bin", job.to), instances);
                    }
                }
            }
            if listing::on() {
                let pipe = if self.compute_queue { Pipe::Async } else { Pipe::Compute };
                let what: Vec<String> = jobs.iter().map(|j| format!("{:#x}{} of {}", j.to, if j.again { " again" } else { "" }, j.of.count)).collect();
                // (What the card reads for them, from and to: whoever writes there while they are built spoils them.)
                let mut reads: Vec<String> = Vec::new();
                for j in jobs {
                    if j.of.kind == TOP {
                        reads.push(format!("{:x}..{:x}", j.of.at, j.of.at + 64 * u64::from(j.of.count)));
                        continue;
                    }
                    for g in j.of.geometries() {
                        let [numbers, corners] = g.bytes();
                        reads.push(format!("{:x}..{:x}", g.corners_at(), g.corners_at() + corners));
                        if g.counts().0 != 0 {
                            reads.push(format!("{:x}..{:x}", g.numbers_at(), g.numbers_at() + numbers));
                        }
                    }
                }
                self.write_down(pipe, &format!("structures {} READS {}", what.join(", "), reads.join(" ")), None, None, None);
            }
        }
    }

    /// Keeps all that rays can hit for files beside the frame's list, if it is wanted ([`listing::rays`]).
    ///
    /// # Safety
    /// As [`Recorder::begin`].
    pub(crate) unsafe fn keep_rays(&mut self) {
        // SAFETY: the caller's; buffers that live as long as the renderer.
        unsafe {
            if !listing::rays() || !self.begin() {
                return;
            }
            self.barriers();
            self.wants_rays();
            let (list, r) = (self.list(), self.shared());
            self.tracker.memory();
            self.tracker.emit(&list);
            for (end, buffer, bytes) in r.rays.all() {
                listing::keep(&list, &r.device, end.into(), buffer, 0, bytes);
            }
            listing::lay("-structures.txt".into(), r.rays.text().into_bytes());
            listing::lay("-past.txt".into(), r.rays.past().into_bytes());
            self.tracker.memory();
            self.worked = true;
        }
    }

    /// The card's address of bytes of the engine's (0: they are nowhere).
    fn on_card(&self, address: u64, len: u64) -> u64 {
        let space = &self.shared().space;
        let address = space.title_address(address);
        self.reach("a ray structure's input", address, len);
        space.va(address)
    }

    /// Room on the bench, which was seen to have it.
    fn bench(&mut self, bytes: u64) -> u64 {
        let b = self.bench.as_mut().expect("a bench");
        let at = b.used;
        b.used = (at + bytes).next_multiple_of(256);
        debug_assert!(b.used <= b.bytes);
        b.va + at
    }

    /// Adds a job to those that can run beside each other. What is in the way of it runs first.
    unsafe fn prepare(&mut self, batch: &mut Batch, job: &Job) -> Result<(), String> {
        let r = self.shared();
        let all = &r.rays;
        let (room, before) = all.at(job.to).ok_or("a structure without memory of ours")?;
        let top = job.of.kind == TOP;
        // SAFETY: the caller's: geometry the engine has described.
        let geometries = unsafe { job.of.geometries() };
        let sum = job.of.sum(&geometries);
        let again = job.again && before.is_some_and(|b| b.sum == sum && b.flags & ALLOW_UPDATE != 0 && all.may_be_updated(top, b.flags, job.of.wanted()));
        // (Asked now: what the engine was told once may have been for fewer instances.)
        let (flags, sizes) = all.chosen(&job.of, &geometries);
        if !again && sizes[0] > room {
            return Err("a structure that takes more than its memory".into());
        }
        let notes = sizes[if again { 2 } else { 1 }].max(256).next_multiple_of(256);

        // Where everything is, before anything is written down of it.
        let kept = self.kept.as_ref().filter(|_| self.other).and_then(|k| k.these.iter().find(|t| t.0 == job.of.at)).map(|t| t.1);
        let instances = if top { kept.unwrap_or_else(|| self.on_card(job.of.at, 64 * u64::from(job.of.count))) } else { 0 };
        if top && job.of.count != 0 && instances == 0 {
            return Err("a structure whose instances are nowhere".into());
        }
        let mut places = Vec::with_capacity(geometries.len());
        for g in &geometries {
            let [numbers, corners] = g.bytes();
            let numbers_at = if g.counts().0 != 0 { self.on_card(g.numbers_at(), numbers) } else { 0 };
            // (What says how to read small corners lies in front of them.)
            let head = if g.small() { SMALL_HEAD } else { 0 };
            let corners_at = match if corners != 0 { self.on_card(g.corners_at() - head, head + corners) } else { 0 } {
                0 => 0,
                at => at + head,
            };
            if numbers != 0 && g.counts().0 != 0 && numbers_at == 0 || corners != 0 && corners_at == 0 {
                return Err("a structure whose triangles are nowhere".into());
            }
            places.push([numbers_at, corners_at]);
        }

        if top && crash::on() {
            // SAFETY: the caller's.
            unsafe { self.look_at(job) };
        }
        let descriptions = if top { 64 * u64::from(job.of.count) } else { 0 };
        let needs = notes + 512 + descriptions + geometries.iter().map(|g| g.unpacked().iter().sum::<u64>()).sum::<u64>();
        // SAFETY: the caller's.
        unsafe { self.make_room(batch, needs, job) }?;
        let mut build = Build { to: job.to, of: job.of, flags, again, instances, geometries: Vec::with_capacity(geometries.len()), notes: 0, size: None, says: None };
        let triangles: u32 = geometries.iter().map(Geometry::triangles).sum();
        let kept = if top { 4 * u64::from(job.of.count) } else { 4 * (geometries.len() as u64 + 2) + 36 * u64::from(triangles) };
        let is = Built { flags, sum, small: again && before.is_some_and(|b| b.small) };
        let (place, says) = all.built(job.to, is, kept, top);
        build.says = says;

        let mut first = 0;
        for (i, (g, &[mut numbers_at, mut corners_at])) in geometries.iter().zip(&places).enumerate() {
            let [numbers, corners] = g.unpacked();
            if numbers != 0 {
                let to = self.bench(numbers);
                let (from, at) = split(numbers_at);
                let end = self.end_of(g.numbers_at(), at);
                let words = vec![g.triangles(), at, end, g.counts().1, u32::from(g.turned())];
                batch.unpacking.push(Run { step: Step::Triangles, words, from: [from; 2], to, beside: 0, groups: g.triangles().div_ceil(THREADS * TRIANGLES_A_THREAD) });
                numbers_at = to;
            } else if g.turned() {
                r.why("a geometry whose triangles are turned and not packed");
            }
            if corners != 0 {
                let to = self.bench(corners);
                let (from, at) = split(corners_at - SMALL_HEAD);
                let end = self.end_of(g.corners_at() - SMALL_HEAD, at);
                let words = vec![g.counts().1, at, end, g.stride() as u32, 0];
                batch.unpacking.push(Run { step: Step::Corners, words, from: [from; 2], to, beside: 0, groups: g.counts().1.div_ceil(THREADS) });
                corners_at = to;
            }
            // (Rows of four floats, in the record itself.)
            let rows = match g.transform() {
                0 => [1.0f32, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0],
                // SAFETY: the caller's.
                at => unsafe { get(at as usize) },
            };
            let moved = if g.transform() == 0 {
                0
            } else {
                let (at, to) = self.room(48, 16);
                // SAFETY: room for them.
                unsafe { to.cast::<[f32; 12]>().write_unaligned(rows) };
                r.views.tables.va + at
            };
            build.geometries.push(g.for_card([moved, numbers_at, corners_at]));
            if place != NOWHERE {
                let ((from, at), (others, numbers_from)) = (split(corners_at), split(numbers_at));
                let here = if g.counts().1 == 0 { 0 } else { g.triangles() };
                let mut words: Vec<u32> = rows.iter().map(|f| f.to_bits()).collect();
                words.extend([here, first, i as u32, geometries.len() as u32]);
                words.extend([g.corners_format(), if g.small() { 12 } else { g.stride() as u32 }, at, g.counts().1]);
                words.extend([g.number_bytes(), numbers_from, place, triangles]);
                let of_nothing = r.nothing.va;
                let from = [if from == 0 { of_nothing } else { from }, if others == 0 { of_nothing } else { others }];
                batch.beside.push(Run { step: Step::Positions, words, from, to: all.pool(), beside: 0, groups: here.div_ceil(THREADS).max(1) });
            }
            first += g.triangles();
        }
        if top && job.of.count != 0 {
            let (table, [low, high, entries]) = all.places();
            let (from, at) = split(instances);
            let words = vec![job.of.count, at, place, low, high, entries];
            let beside = self.bench(descriptions);
            build.instances = beside;
            batch.unpacking.push(Run { step: Step::Instances, words, from: [from, table], to: all.pool(), beside, groups: job.of.count.div_ceil(THREADS) });
        }
        build.notes = self.bench(notes);
        if job.size_to != 0 {
            build.size = Some((self.bench(8), job.size_to));
        }
        batch.builds.push(build);

        let c = &all.counts;
        if top {
            c.of_instances.fetch_add(1, Relaxed);
            c.instances.fetch_add(job.of.count.into(), Relaxed);
            clock::MADE[4].fetch_add(job.of.count.into(), Relaxed);
        } else {
            if again { &c.updated } else { &c.built }.fetch_add(1, Relaxed);
            c.anew.fetch_add(u64::from(job.again && !again), Relaxed);
            c.of_files.fetch_add(u64::from(job.of_file), Relaxed);
            c.triangles.fetch_add(triangles.into(), Relaxed);
            clock::MADE[2 * usize::from(again)].fetch_add(1, Relaxed);
            clock::MADE[2 * usize::from(again) + 1].fetch_add(triangles.into(), Relaxed);
        }
        Ok(())
    }

    /// What the instances of a structure name that the builder must not see ([`crash`]): read from the card's memory, slowly.
    unsafe fn look_at(&self, job: &Job) {
        let r = self.shared();
        for i in 0..job.of.count {
            let mut d = [0u32; 16];
            // SAFETY: our own words; memory that was seen to be there.
            if !unsafe { r.space.read(r.space.title_address(job.of.at + 64 * u64::from(i)), d.as_mut_ptr().cast(), 64) } {
                r.why("instances that cannot be read");
                return;
            }
            let at = u64::from(d[14]) | u64::from(d[15]) << 32;
            let bad = match r.rays.at(at) {
                Some((_, Some(built))) if built.flags & !0x3f == 0 => None,
                Some((_, Some(_))) => Some("an instance of a structure with odd flags"),
                Some((_, None)) => Some("an instance of a structure nobody built"),
                None if at == 0 => Some("an instance of no structure"),
                None if r.rays.holds(at) => Some("an instance of a structure that was given back or never taken"),
                None => Some("an instance of a structure that is not ours"),
            };
            if let Some(why) = bad {
                r.why_of(why, || format!("{i} of {} for {:#x}: {d:x?}", job.of.count, job.to));
            }
            if d[..12].iter().any(|f| f & 0x7f80_0000 == 0x7f80_0000) {
                r.why_of("an instance that lies nowhere", || format!("{i} of {} for {:#x}: {d:x?}", job.of.count, job.to));
            }
        }
    }

    /// How far a program of ours may read from an address of the engine's on, counted from the 16 bytes it lies in (`at` behind them).
    fn end_of(&self, address: u64, at: u32) -> u32 {
        let space = &self.shared().space;
        (space.room(space.title_address(address)) + u64::from(at)).min(0xffff_fff0) as u32 & !3
    }

    /// Sees to it that the bench has room for a build. (What is built there twice is built one after the other, and one of instances is not built beside
    /// what they are.)
    unsafe fn make_room(&mut self, batch: &mut Batch, bytes: u64, job: &Job) -> Result<(), String> {
        let full = self.bench.as_ref().is_none_or(|b| b.used + bytes > b.bytes);
        if full || batch.builds.iter().any(|b| b.to == job.to || b.of.kind != job.of.kind) {
            // SAFETY: the caller's.
            unsafe { self.finish(batch) };
        }
        if self.bench.as_ref().is_none_or(|b| bytes > b.bytes) {
            let r = self.shared();
            let bytes = bytes.next_power_of_two().max(BENCH);
            let buffer = rays::own_buffer(&r.device, bytes)?;
            // SAFETY: a plain query.
            let va = unsafe { buffer.GetGPUVirtualAddress() };
            if let Some(old) = self.bench.replace(Bench { buffer, va, bytes, used: 0 }) {
                r.rays.no_longer(old.buffer);
            }
        }
        Ok(())
    }

    /// Records everything of a batch.
    unsafe fn finish(&mut self, batch: &mut Batch) {
        let batch = std::mem::take(batch);
        if let Some(b) = &mut self.bench {
            b.used = 0;
        }
        if batch.builds.is_empty() {
            return;
        }
        let r = self.shared();
        let list = self.list();
        let kind = if batch.builds.iter().any(|b| b.of.kind == TOP) { (clock::INSTANCES, "structures for rays, of instances") } else { (clock::STRUCTURES, "structures for rays") };
        self.mark(clock::UNPACKING, || "structures for rays, unpacking".into());
        self.tracker.memory();
        self.tracker.emit(&list);
        // SAFETY: the caller's list; buffers that live as long as it runs; programs of ours, whose root signature has these parameters.
        unsafe {
            let run = |runs: &[Run]| {
                let mut last = None;
                for step in runs {
                    if last != Some(step.step) {
                        last = Some(step.step);
                        list.SetPipelineState(r.rays.program(step.step));
                    }
                    list.SetComputeRoot32BitConstants(0, step.words.len() as u32, step.words.as_ptr().cast(), 0);
                    list.SetComputeRootShaderResourceView(1, step.from[0]);
                    list.SetComputeRootShaderResourceView(2, step.from[1]);
                    list.SetComputeRootUnorderedAccessView(3, step.to);
                    list.SetComputeRootUnorderedAccessView(4, if step.beside != 0 { step.beside } else { step.to });
                    list.Dispatch(step.groups, 1, 1);
                }
            };
            if !batch.unpacking.is_empty() || !batch.beside.is_empty() {
                list.SetComputeRootSignature(&r.rays.signature);
                self.state = 0;
                self.sets[1] = Set::default();
            }
            if !batch.unpacking.is_empty() {
                run(&batch.unpacking);
                rays::barrier(&list);
                r.rays.counts.unpacked.fetch_add(batch.unpacking.iter().filter(|r| r.step != Step::Instances).count() as u64, Relaxed);
            }
            run(&batch.beside);
            let at_once = r.rays.at_once();
            if at_once.is_some() && !batch.beside.is_empty() {
                rays::barrier(&list);
            }
            self.mark(kind.0, || kind.1.into());
            for (i, b) in batch.builds.iter().enumerate() {
                if at_once.is_some_and(|most| i != 0 && i % most == 0) {
                    rays::barrier(&list);
                }
                self.crumb(|| format!("build {:#x} kind {} of {} flags {:#x}{}", b.to, b.of.kind, b.of.count, b.flags, if b.again { " again" } else { "" }));
                let flags = if b.again { r.rays.again(b.flags) } else { b.flags };
                let count = if b.of.kind == TOP { b.of.count } else { b.geometries.len() as u32 };
                let desc = D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_DESC {
                    DestAccelerationStructureData: b.to,
                    Inputs: rays::inputs(b.of.kind, flags, count, b.instances, &b.geometries),
                    SourceAccelerationStructureData: if b.again { b.to } else { 0 },
                    ScratchAccelerationStructureData: b.notes,
                };
                let size = b.size.map(|(at, _)| D3D12_RAYTRACING_ACCELERATION_STRUCTURE_POSTBUILD_INFO_DESC {
                    DestBuffer: at,
                    InfoType: D3D12_RAYTRACING_ACCELERATION_STRUCTURE_POSTBUILD_INFO_COMPACTED_SIZE,
                });
                list.BuildRaytracingAccelerationStructure(&desc, size.as_ref().map(std::slice::from_ref));
            }
            rays::barrier(&list);
            write(&list, batch.builds.iter().filter_map(|b| b.says));
            // The engine's processor reads the sizes some frames from now. Until then they say nothing.
            let mut copied = false;
            for (at, object) in batch.builds.iter().filter_map(|b| b.size) {
                let address = r.space.title_address(self.arguments_in(object, 0));
                self.reach("a ray structure's size", address, 8);
                if let Some(p) = r.space.pointer(address) {
                    p.cast::<u64>().write_unaligned(0);
                }
                let (Some((buffer, to)), Some(bench)) = (r.space.place(address), &self.bench) else {
                    r.why("a structure's smaller size has nowhere to go");
                    continue;
                };
                list.CopyBufferRegion(buffer, to, &bench.buffer, at - bench.va, 8);
                copied = true;
            }
            if copied {
                rays::barrier(&list);
            }
        }
        self.tracker.memory();
        self.worked = true;
    }
}

/// (The least a packed buffer is, for a source that says nothing.)
const _: () = assert!(PACKED_HEAD == 12 && NOWHERE == u32::MAX);
