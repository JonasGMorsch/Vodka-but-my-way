//! The same panels for a renderer that presents by itself (`LARP_DIRECT=1`): each as a plain picture, drawn again only when what it shows changed.
//! F9 and F10 are drawn on a thread of their own; until a new picture is there the last one stays.

use larp_core::sync::{Arc, Mutex, MutexGuard, OnceLock};
use std::sync::mpsc::{self, SyncSender};
use std::time::Instant;

use larp_overlay::Flat;

use super::copy::Output;
use super::fit::Room;
use super::places::{Job, PLACES, Place};

/// What such a renderer knows and nobody here can count.
#[derive(Clone, Copy, Default)]
pub struct Figures {
    /// Pictures the window shows a second, if some of them are generated.
    pub shown: Option<f32>,
    /// Who makes those.
    pub maker: &'static str,
    /// How busy the card is, in percent.
    pub busy: Option<f32>,
    /// Bytes of the card's memory: what the game has, and what Windows gives it.
    pub memory: Option<[u64; 2]>,
    /// What the upscaler takes and makes.
    pub sizes: Option<[u32; 4]>,
    /// Pipelines asked for and not made yet.
    pub waiting: u64,
}

static FIGURES: OnceLock<fn() -> Figures> = OnceLock::new();

pub fn figures_from(of: fn() -> Figures) {
    let _ = FIGURES.set(of);
}

/// What such a renderer holds, asked for twice a second at the most (it adds it up).
#[derive(Clone, Default)]
pub(super) struct Holds {
    /// Pipelines that are made.
    pub(super) ready: u64,
    /// The card's memory by what it is for.
    pub(super) parts: Vec<(&'static str, u64)>,
    /// Megabytes the processor wrote into the card's memory for a frame.
    pub(super) copied_mb: Option<f32>,
}

type Ask = fn() -> (u64, Vec<(&'static str, u64)>, u64);
static HOLDS: OnceLock<Ask> = OnceLock::new();

pub fn holds_from(of: Ask) {
    let _ = HOLDS.set(of);
}

pub(super) fn holds() -> Holds {
    /// When it was asked, at which frame, the bytes there were.
    type Last = (Instant, u64, u64);
    static LAST: Mutex<Option<(Last, Holds)>> = Mutex::new(None);
    let Some(of) = HOLDS.get() else { return Holds::default() };
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(((when, ..), holds)) = &*last
        && when.elapsed().as_millis() < 500
    {
        return holds.clone();
    }
    let (ready, parts, bytes) = of();
    let frame = crate::frame::current();
    let copied_mb = last.as_ref().and_then(|((_, n, before), _)| (frame > *n).then(|| (bytes.saturating_sub(*before) as f64 / (frame - n) as f64 / 1e6) as f32));
    let holds = Holds { ready, parts, copied_mb };
    *last = Some(((Instant::now(), frame, bytes), holds.clone()));
    holds
}

pub(super) fn figures() -> Option<Figures> {
    FIGURES.get().map(|of| of())
}

/// A frame of the title's begins.
pub(crate) fn frame() {
    super::perf::frame(Instant::now());
}

struct Made {
    job: Arc<Job>,
    /// None: it does not fit.
    flat: Option<Arc<Flat>>,
}

#[derive(Default)]
struct Kept {
    asked: Option<Arc<Job>>,
    made: Option<Made>,
}

static KEPT: [Mutex<Kept>; 4] = [const { Mutex::new(Kept { asked: None, made: None }) }; 4];

fn kept(place: Place) -> MutexGuard<'static, Kept> {
    KEPT[place as usize].lock().unwrap_or_else(|e| e.into_inner())
}

fn draw(place: Place, job: Arc<Job>) {
    let flat = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| job.flat())).unwrap_or_else(|_| {
        tracing::warn!("overlay: drawing panicked");
        None
    });
    let mut kept = kept(place);
    if kept.asked.as_ref().is_some_and(|asked| Arc::ptr_eq(asked, &job)) {
        kept.asked = None;
        kept.made = Some(Made { job, flat: flat.map(Arc::new) });
    }
}

fn worker() -> Option<&'static SyncSender<()>> {
    static WORKER: OnceLock<Option<SyncSender<()>>> = OnceLock::new();
    WORKER
        .get_or_init(|| {
            let (wake, asked) = mpsc::sync_channel(1);
            let work = move || {
                while asked.recv().is_ok() {
                    for place in [Place::Middle, Place::Corner] {
                        let job = kept(place).asked.clone();
                        if let Some(job) = job {
                            draw(place, job);
                        }
                    }
                }
            };
            std::thread::Builder::new().name("larp-overlay".into()).spawn(work).ok().map(|_| wake)
        })
        .as_ref()
}

/// The panels over a picture of `size`, the last one on top.
pub fn over(size: [u32; 2]) -> Vec<Arc<Flat>> {
    let mut all = Vec::new();
    if !super::shown() {
        return all;
    }
    let size = (size[0], size[1]);
    let menu = super::menu_shown();
    let mut room = Room::default();
    let mut middle = None;
    for place in [Place::Middle].into_iter().chain(PLACES.into_iter().filter(|&p| p != Place::Middle)) {
        if menu && matches!(place, Place::Top | Place::Alert) {
            continue;
        }
        let output = Output::new(place, size);
        let Some(job) = place.job(output, if matches!(place, Place::Top | Place::Alert) { room } else { Room::default() }) else {
            *kept(place) = Kept::default();
            continue;
        };
        let (current, slow) = {
            let mut kept = kept(place);
            let same = |old: &Arc<Job>| old.same(&job);
            // (One at a time: a panel that changes faster than it is drawn still gets on the screen.)
            let ask = kept.asked.is_none() && !kept.made.as_ref().is_some_and(|made| same(&made.job));
            if ask {
                kept.asked = Some(job.clone());
            }
            if kept.made.as_ref().is_some_and(|made| !made.job.fits(&job)) {
                kept.made = None;
            }
            (!ask, matches!(place, Place::Middle | Place::Corner))
        };
        if !current {
            match worker().filter(|_| slow) {
                Some(worker) => drop(worker.try_send(())),
                None => draw(place, job),
            }
        }
        let kept = kept(place);
        let Some(made) = kept.made.as_ref() else { continue };
        let Some(flat) = made.flat.clone() else { continue };
        match place {
            Place::Middle => {
                let job = made.job.clone();
                drop(kept);
                job.presented();
                middle = Some(flat);
                continue;
            }
            Place::Corner => {
                let across = |a: usize| {
                    middle.as_ref().is_some_and(|m: &Arc<Flat>| flat.at[a] < m.at[a] + m.size[a] && m.at[a] < flat.at[a] + flat.size[a])
                };
                if across(0) && across(1) {
                    continue;
                }
                room.reserve_at(output.position, flat.at, flat.size);
            }
            Place::Top => room.top_bottom = flat.at[1] + flat.size[1],
            Place::Alert => {}
        }
        all.push(flat);
    }
    all.extend(middle);
    all
}

#[cfg(test)]
mod tests {
    use super::*;
    use larp_overlay::PerfView;

    #[test]
    fn a_panel_becomes_a_picture_and_stays_the_same_one() {
        super::super::show_perf(PerfView { fps: Some(40.0), ..Default::default() });
        let mut there = Vec::new();
        for _ in 0..400 {
            there = over([2560, 1440]);
            if !there.is_empty() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        let [flat] = &there[..] else { panic!("{} panels", there.len()) };
        assert_eq!(flat.texels.len(), (flat.size[0] * flat.size[1]) as usize);
        assert!(flat.texels.iter().any(|t| t >> 24 != 0));
        assert!(Arc::ptr_eq(flat, &over([2560, 1440])[0]));
        super::super::hide_corner();
        assert!(over([2560, 1440]).is_empty());
    }
}
