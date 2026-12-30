//! The pipelines of the engine's pipeline objects ([`super::pipelines`] has them by description).
//!
//! The engine draws with an object of its device's; what it described when it created the object was written down then
//! ([`super::device::described`]). An object's address is used again when it is gone, so the description decides: another one at the same address
//! is another pipeline.
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex, OnceLock, RwLock};
use std::time::{Duration, Instant};

use super::ahead::{Drawn, Wanted};
use super::created;
use super::desc::Pipeline;
use super::fast::Map;
use super::parts;
use super::pipelines::{Made, Pipelines};
use super::slow::{self, On};

/// After so many turns what was drawn with in them is written down ([`Drawn::lately`]).
const LATELY: u32 = 120;

/// What the engine's object stands for.
pub(crate) struct Program {
    of: Pipeline,
    /// The engine's words for it.
    words: Arc<[u8]>,
    /// As drawn as a rule, and the form that leaves out pixels of each four ([`super::engine::quad_pixels`]).
    whole: Arc<Made>,
    quad: OnceLock<Arc<Made>>,
    pub(crate) samples: u32,
    pub(crate) sample_mask: u32,
    /// In how many parts its dispatches run whose numbers of groups the card reads ([`super::parts`]).
    pub(super) parts: u32,
    /// Where it stands in the list of those.
    pub(super) whose: u32,
    /// Its draws may change places with those of others that have the same number here; none: with nobody's ([`super::sorted::rule`]).
    pub(super) rule: Option<u64>,
    /// Whether it asks for the stencil or writes it: else the value set for that is no matter.
    pub(super) stencil: bool,
}

/// The words the engine described an object with.
pub(crate) type Describe = Box<dyn Fn(usize) -> Option<Arc<[u8]>> + Send + Sync>;

type Known = (Arc<[u8]>, Option<Arc<Program>>);

pub(crate) struct Programs {
    pub(crate) pipelines: Arc<Pipelines>,
    describe: Describe,
    by_object: RwLock<Map<usize, Known>>,
    /// Draws wait this long for a pipeline that is not made yet; then they are left out.
    wait: Duration,
    /// The list of what is drawn with, for the next start.
    drawn: Option<Drawn>,
    pub(crate) counts: Counts,
    failed: Mutex<Vec<String>>,
}

#[derive(Default)]
pub(crate) struct Counts {
    objects: AtomicU64,
    /// Objects nobody described, or whose description says something new.
    unknown: AtomicU64,
    /// Draws and dispatches left out because their pipeline was not there yet, and because there never will be one.
    pub(crate) late: AtomicU64,
    pub(crate) without: AtomicU64,
    waited_us: AtomicU64,
}

/// `LARP_PC_RENDER_CLAIM=0`: only the threads for it make pipelines.
fn claims() -> bool {
    static OFF: OnceLock<bool> = OnceLock::new();
    !*OFF.get_or_init(|| std::env::var("LARP_PC_RENDER_CLAIM").is_ok_and(|v| v.trim() == "0"))
}

impl Program {
    /// The hash of its mesh program, if it has one.
    pub(crate) fn mesh(&self) -> Option<u64> {
        self.of.mesh
    }

    /// It draws the lit windows of houses far away. The engine has the card work out which ones there are, and asks for no barrier between that and the draws
    /// that read it: a console's card has them done by then, another draws last frame's windows or none, and they flash. (vodka-rdna #532, by way of
    /// pyrodonkey's Hustler-AMD.)
    pub(crate) fn draws_far_windows(&self) -> bool {
        self.of.pixel == Some(0xa09d_cf11_2c93_45a7)
    }

    /// It paints a film's black bars into the finished picture and puts the scene's depth back below them (`PS_BlitColourAndDepth`).
    pub(crate) fn paints_the_bars(&self) -> bool {
        self.of.pixel == Some(0x813a_7ead_7f09_ebd7)
    }

    /// It adds up how many pixels are how bright, for the exposure, or reads the sums. The engine says no wait between the two that covers it: a card that
    /// runs both at once finds nothing in the counts, and the picture is white. (From Xiaohu 4.0.3, GPL-3.0-or-later.)
    pub(crate) fn weighs_the_picture(&self) -> bool {
        const WEIGH: [u64; 4] = [0x214c_ae4f_6e1e_f745, 0xe622_b718_b6d9_b057, 0xbf7d_40e7_0aec_fd3f, 0x647d_1f74_5d5a_8a3a];
        self.of.compute.is_some_and(|p| WEIGH.contains(&p))
    }

    /// The hash of its compute program.
    pub(super) fn compute(&self) -> Option<u64> {
        self.of.compute
    }

    /// Its programs' hashes, for people.
    pub(crate) fn names(&self) -> String {
        let of = &self.of;
        let mut names: Vec<String> = Vec::new();
        for (stage, hash) in [("cs", of.compute), ("ms", of.mesh), ("vs", of.vertex), ("ps", of.pixel)] {
            names.extend(hash.map(|h| format!("{stage}={h:016x}")));
        }
        names.join(" ")
    }
}

impl Programs {
    pub(crate) fn new(pipelines: impl Into<Arc<Pipelines>>, describe: Describe, wait: Duration) -> Programs {
        Programs { pipelines: pipelines.into(), describe, by_object: RwLock::default(), wait, drawn: None, counts: Counts::default(), failed: Mutex::default() }
    }

    /// Writes down from now on what is drawn with.
    pub(crate) fn noted_in(self, drawn: Option<Drawn>) -> Programs {
        Programs { drawn, ..self }
    }

    /// Makes what was drawn with in earlier runs, the first of `before` first, and leaves room for what is new. (Behind what a draw waits for.)
    pub(crate) fn ahead(&self, before: &[Wanted]) {
        // (What fails is not tried again in a run. One whose program the engine has yet to hand over is left to the draw that wants it.)
        let there = before.iter().take(self.pipelines.most() * 3 / 4).filter(|(of, _)| !self.pipelines.waits(of));
        there.for_each(|(of, quad)| drop(self.pipelines.prepare(of, *quad)));
    }

    /// Has the driver compile what is in this PC's own list ([`super::met`]) and not kept yet: some pipelines more after each run. How many that were.
    pub(crate) fn keep(&self, list: &Path) -> usize {
        let all = created::pipelines(list).unwrap_or_default();
        all.iter().filter(|of| self.pipelines.keep(of, false) == Ok(true)).count()
    }

    /// A turn of the pipelines is over ([`Pipelines::turn`]). Now and then it is written down what was drawn with lately.
    ///
    /// # Safety
    /// As there.
    pub(crate) unsafe fn turn(&self, through: &dyn Fn(Instant) -> bool) {
        // SAFETY: the caller's.
        let now = unsafe { self.pipelines.turn(through) };
        if now.is_multiple_of(LATELY)
            && let Some(d) = &self.drawn
        {
            d.lately(&self.pipelines.wanted_since(now - LATELY));
        }
    }

    fn note(&self, of: &Pipeline, quad: bool, words: &[u8]) {
        if let Some(d) = &self.drawn {
            d.note(of, quad, words);
        }
    }

    /// What an API object of the engine's draws with. `None`: nobody knows it.
    pub(crate) fn of(&self, object: usize) -> Option<Arc<Program>> {
        let words = (self.describe)(object)?;
        if let Some((w, p)) = self.by_object.read().unwrap_or_else(|e| e.into_inner()).get(&object)
            && Arc::ptr_eq(w, &words)
        {
            return p.clone();
        }
        let program = match created::pipeline(&words) {
            Ok(of) => {
                let whole = self.pipelines.get(&of, false);
                self.note(&of, false, &words);
                let (samples, sample_mask) = of.graphics.as_ref().map_or((1, 1), |g| (g.samples.Count.max(1), g.sample_mask));
                self.counts.objects.fetch_add(1, Relaxed);
                let (parts, whose) = (parts::of(of.compute, crate::settings::output().map(|(w, h)| [w, h])), parts::whose(of.compute));
                let rule = of.graphics.as_ref().and_then(super::sorted::rule);
                let stencil = of.graphics.as_ref().is_some_and(|g| g.depth.StencilEnable.as_bool());
                Some(Arc::new(Program { rule, stencil, of, words: words.clone(), whole, quad: OnceLock::new(), samples, sample_mask, parts, whose }))
            }
            Err(why) => {
                self.counts.unknown.fetch_add(1, Relaxed);
                self.say(&format!("a pipeline's description: {why}"));
                None
            }
        };
        self.by_object.write().unwrap_or_else(|e| e.into_inner()).insert(object, (words, program.clone()));
        program
    }

    #[cfg(test)]
    pub(super) fn joining(&self, file: super::runs::File) {
        self.pipelines.joining(file);
    }

    /// See [`Pipelines::twin`].
    pub(super) fn twin<'a>(&self, made: &'a Made) -> Option<(&'a super::runs::Twin, bool)> {
        self.pipelines.twin(made)
    }

    /// The pipeline to draw with now. `None`: not yet, or never (counted).
    pub(crate) fn ready<'a>(&self, p: &'a Program, quad: bool) -> Option<&'a Arc<Made>> {
        let with_mask = || {
            self.note(&p.of, true, &p.words);
            self.pipelines.get(&p.of, true)
        };
        let made = if quad { p.quad.get_or_init(with_mask) } else { &p.whole };
        if self.pipelines.want(made) {
            return Some(made);
        }
        if let Some(why) = made.failed() {
            self.counts.without.fetch_add(1, Relaxed);
            self.say(why);
            return None;
        }
        // (It may only have been asked for ahead of its time, or its state went because nobody wanted it for long: now it is wanted.)
        let _ = self.pipelines.get(&p.of, quad);
        let began = Instant::now();
        // (What a dispatch writes is read in the same frame, so it is made here rather than behind others.)
        let claims = p.of.compute.is_some() && claims();
        let there = !self.wait.is_zero() && (claims && self.pipelines.claim(made) || made.wait(self.wait).is_some());
        self.counts.waited_us.fetch_add(began.elapsed().as_micros() as u64, Relaxed);
        slow::spent(On::Programs, began.elapsed());
        slow::span(began, "waits for a program", String::new);
        if !there {
            self.counts.late.fetch_add(1, Relaxed);
        }
        there.then_some(made)
    }

    fn say(&self, why: &str) {
        let mut f = self.failed.lock().unwrap_or_else(|e| e.into_inner());
        if f.len() < 40 && !f.iter().any(|w| w == why) {
            tracing::warn!(why, "PC renderer: a pipeline that will not draw");
            f.push(why.to_owned());
        }
    }

    pub(crate) fn made(&self) -> u64 {
        self.pipelines.stats().made
    }

    pub(crate) fn waiting(&self) -> u64 {
        self.pipelines.stats().waiting
    }

    pub(crate) fn line(&self) -> String {
        let (c, s) = (&self.counts, self.pipelines.stats());
        let n = |v: &AtomicU64| v.load(Relaxed);
        format!(
            "pipelines: {} objects of the engine's ({} not understood), {} made in {:.0} ms of threads (longest {:.0} ms), {} of them from disk in {:.0} ms ({} of these compiled again), {} gone again ({} \
             may stay), {} waiting, {} failed; \
             {} draws left out until theirs is there, {} for good; waited {} ms; {} root signatures; {}; {} drawn with so far, in all runs",
            n(&c.objects),
            n(&c.unknown),
            s.made,
            s.milliseconds,
            s.longest_milliseconds,
            s.from_disk,
            s.from_disk_milliseconds,
            s.compiled_again,
            s.gone,
            self.pipelines.most(),
            s.waiting,
            s.failed,
            n(&c.late),
            n(&c.without),
            n(&c.waited_us) / 1000,
            s.signatures,
            self.pipelines.kept(),
            self.drawn.as_ref().map_or(0, Drawn::len)
        )
    }
}
