//! What held a long frame up (`docs/PC_RENDER.md`, "Long frames").
//!
//! A player feels the few long frames, not the many usual ones. Whatever of ours may hold one up notes how long it did, each kind in a sum of its own
//! ([`On`]). When the window shows a frame that took much longer than those before it, the log says how much of each kind there was since the last.
//! Together that can be more than the frame took, for many threads work on one; and what the engine itself was slow with is not in it: a long frame
//! with next to nothing noted is the engine's (or Windows').
use std::fmt::Write as _;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::{LazyLock, Mutex, PoisonError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// What can hold a frame up.
#[derive(Clone, Copy)]
pub(crate) enum On {
    /// A draw waits for its graphics program.
    Programs,
    /// Work the engine does only once waits for a texture of the files.
    Textures,
    /// A texture of the files gets its memory on the card.
    Making,
    /// It has to wait for a new heap: none had room, and none was made ahead. (Part of [`On::Making`].)
    Room,
    /// A texture the engine draws into is made at its first use.
    Targets,
    /// Memory is shown to the card.
    Mapping,
    /// Heaps that had not been made ahead. (Part of [`On::Mapping`].)
    Heaps,
    /// The engine's buffers are followed.
    Buffers,
    /// A context gets a page for the frame's data.
    Pages,
    /// Lists go to the card.
    Lists,
    /// A thread of the engine's sleeps until the card is so far.
    Card,
    /// The picture goes to the window.
    Screen,
    /// The engine gets memory from Windows, or gives it back.
    Memory,
    /// The driver takes its time with a draw or a dispatch (known only while its calls are timed).
    Driver,
}

const NAMES: [&str; 14] = [
    "waiting for graphics programs",
    "waiting for textures",
    "making textures",
    "making memory for textures",
    "making what is drawn into",
    "mapping memory",
    "making memory for that",
    "buffers",
    "pages",
    "handing lists over",
    "asleep until the card was so far",
    "handing the picture over",
    "memory from Windows",
    "long calls of the driver",
];
/// How many of the longest are told of at a time.
const TOLD: usize = 4;
/// Less than this of anything is not worth a word.
const LITTLE: Duration = Duration::from_micros(300);

/// How long (nanoseconds), and how often, of each kind since the start.
static SPENT: [[AtomicU64; 2]; NAMES.len()] = [const { [const { AtomicU64::new(0) }; 2] }; NAMES.len()];

/// A frame may have been held up for so long.
pub(crate) fn spent(on: On, time: Duration) {
    let [all, times] = &SPENT[on as usize];
    all.fetch_add(time.as_nanos() as u64, Relaxed);
    times.fetch_add(1, Relaxed);
}

/// Whether the calls into the driver are timed.
static TIMED: AtomicBool = AtomicBool::new(false);
/// A call of the driver's that takes this long is one to tell of. (Usually it is a microsecond.)
const HELD: Duration = Duration::from_millis(1);
/// So many are told of one by one.
const MOST: u64 = 500;

/// From now on the calls into the driver are timed.
pub(super) fn time_calls() {
    TIMED.store(true, Relaxed);
}

/// A call into the driver begins: when, if anybody wants to know.
#[inline]
pub(super) fn begins() -> Option<Instant> {
    TIMED.load(Relaxed).then(Instant::now)
}

/// It is over. `says`: what it was, if it took long.
#[inline]
pub(super) fn is_over(began: Option<Instant>, says: impl FnOnce() -> String) {
    let Some(took) = began.map(|b| b.elapsed()).filter(|&t| t >= HELD) else { return };
    spent(On::Driver, took);
    if SPENT[On::Driver as usize][1].load(Relaxed) <= MOST {
        tracing::info!("PC renderer: the driver took {:.1} ms {}", ms(took), says());
    }
}

/// `LARP_PC_RENDER_SPANS=1`: what took [`PIECE`] and more is kept one by one, and a long frame says which of it there was, when and on what thread.
/// (To find causes with. The sums do not tell what happened at one time.)
pub(crate) static SPANS: LazyLock<bool> = LazyLock::new(|| std::env::var("LARP_PC_RENDER_SPANS").is_ok_and(|v| v == "1"));
const PIECE: Duration = Duration::from_micros(300);

struct Span {
    began: Instant,
    over: Instant,
    thread: String,
    what: &'static str,
    detail: String,
}

/// The last ones.
#[derive(Default)]
struct Spans(VecDeque<Span>);

impl Spans {
    const MOST: usize = 4096;

    fn one(&mut self, s: Span) {
        if self.0.len() == Self::MOST {
            self.0.pop_front();
        }
        self.0.push_back(s);
    }

    /// Those that were going on between two moments, in the order they began in: from when on, for how long (milliseconds), who, what.
    fn between(&self, from: Instant, to: Instant) -> String {
        let mut some: Vec<&Span> = self.0.iter().filter(|s| s.over > from && s.began < to).collect();
        some.sort_by_key(|s| s.began);
        let mut all = String::new();
        for s in some {
            let at = if s.began >= from { ms(s.began - from) } else { -ms(from - s.began) };
            let _ = write!(all, " | {at:.1}+{:.1} [{}] {}{}", ms(s.over - s.began), s.thread, s.what, s.detail);
        }
        all
    }
}

static KEPT: Mutex<Spans> = Mutex::new(Spans(VecDeque::new()));

/// Something is over that began then.
pub(crate) fn span(began: Instant, what: &'static str, detail: impl FnOnce() -> String) {
    if *SPANS && began.elapsed() >= PIECE {
        let of = std::thread::current();
        // SAFETY: a plain query.
        let thread = of.name().map_or_else(|| unsafe { windows::Win32::System::Threading::GetCurrentThreadId() }.to_string(), str::to_owned);
        let s = Span { began, over: Instant::now(), thread, what, detail: detail() };
        KEPT.lock().unwrap_or_else(PoisonError::into_inner).one(s);
    }
}

type Sums = [[u64; 2]; NAMES.len()];

/// A frame a player sees as a stop. Each is told of at once, with what held it up, also in a log that has warnings only ...
const STOP: Duration = Duration::from_millis(150);
/// ... up to so many.
const STOPS: u64 = 200;
/// `LARP_PC_LONG_MARK=<file>`: the same line goes into this file, for a recorder that waits for it (at most every ten seconds).
static MARK: LazyLock<Option<std::path::PathBuf>> = LazyLock::new(|| std::env::var_os("LARP_PC_LONG_MARK").map(Into::into));

fn stopped(long: &Long) {
    static TOLD: AtomicU64 = AtomicU64::new(0);
    static LAST: Mutex<Option<Instant>> = Mutex::new(None);
    if TOLD.fetch_add(1, Relaxed) < STOPS {
        // (Whether the card was full is the first question. What is read here is from after the frame.)
        let memory = super::card::memory().map_or_else(String::new, |m| format!("; {}", super::card::memory_line(m)));
        tracing::warn!("PC renderer: the picture stood still: {long}{memory}");
    }
    let Some(file) = &*MARK else { return };
    let mut last = LAST.lock().unwrap_or_else(PoisonError::into_inner);
    if last.is_none_or(|l| l.elapsed() > Duration::from_secs(10)) {
        *last = Some(Instant::now());
        let line = long.to_string();
        std::thread::spawn(move || std::fs::write(file, line));
    }
}

/// A frame that took long.
struct Long {
    number: u64,
    took: Duration,
    /// When it was over, by the clock the log goes by.
    over: SystemTime,
    of: Sums,
    /// [`SPANS`].
    spans: String,
}

/// The long frames of some seconds.
#[derive(Default)]
pub(super) struct Slow {
    before: Sums,
    longest: Vec<Long>,
}

/// From when on a frame is one a player feels, when one usually takes `usual`.
pub(super) fn late(usual: Duration) -> Duration {
    (usual * 3 / 2).max(usual + Duration::from_millis(6))
}

/// Whether one that took so long is (nobody knows, if nobody knows what is usual: nought).
fn is_long(took: Duration, usual: Duration) -> bool {
    !usual.is_zero() && took > if *SPANS { usual + Duration::from_millis(4) } else { late(usual) }
}

impl Slow {
    /// A frame is over.
    pub(super) fn frame(&mut self, number: u64, took: Duration, usual: Duration) {
        let now = SPENT.each_ref().map(|s| s.each_ref().map(|n| n.load(Relaxed)));
        let mut of = now;
        for (new, old) in of.iter_mut().flatten().zip(self.before.iter().flatten()) {
            *new -= old;
        }
        self.before = now;
        if !is_long(took, usual) {
            return;
        }
        if took >= STOP && !usual.is_zero() {
            stopped(&Long { number, took, over: SystemTime::now(), of, spans: String::new() });
        }
        let at = self.longest.partition_point(|l| l.took >= took);
        let most = if *SPANS { 40 } else { TOLD };
        if at < most {
            let spans = if *SPANS {
                let now = Instant::now();
                KEPT.lock().unwrap_or_else(PoisonError::into_inner).between(now - took, now)
            } else {
                String::new()
            };
            self.longest.insert(at, Long { number, took, over: SystemTime::now(), of, spans });
            self.longest.truncate(most);
        }
    }

    /// The longest since the last call, one a line.
    pub(super) fn told(&mut self) -> Vec<String> {
        std::mem::take(&mut self.longest).iter().map(Long::to_string).collect()
    }
}

impl std::fmt::Display for Long {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let day = self.over.duration_since(UNIX_EPOCH).unwrap_or_default().as_micros() % 86_400_000_000;
        let (s, us) = (day / 1_000_000, day % 1_000_000);
        write!(f, "frame {} took {:.1} ms and was over at {:02}:{:02}:{:02}.{us:06}", self.number, ms(self.took), s / 3600, s / 60 % 60, s % 60)?;
        let mut held: Vec<_> = self.of.iter().zip(NAMES).map(|(&[ns, n], name)| (Duration::from_nanos(ns), n, name)).filter(|h| h.0 >= LITTLE).collect();
        held.sort_by_key(|h| std::cmp::Reverse(h.0));
        if held.is_empty() {
            return write!(f, "; nothing of ours held it up{}", self.spans);
        }
        let mut all = String::new();
        for (time, n, name) in held {
            let _ = write!(all, ", {name} {:.1} ms ({n})", ms(time));
        }
        write!(f, "; meanwhile, all threads together: {}{}", &all[2..], self.spans)
    }
}

fn ms(time: Duration) -> f64 {
    time.as_secs_f64() * 1000.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_call_into_the_driver_is_told_of_once_somebody_asks() {
        let sum = || SPENT[On::Driver as usize].each_ref().map(|n| n.load(Relaxed));
        // How long, and how often.
        let after = |took: Duration| {
            let (before, began) = (sum(), begins());
            std::thread::sleep(took);
            is_over(began, || "for a test".to_owned());
            let now = sum();
            (began.is_some(), [now[0] - before[0], now[1] - before[1]])
        };
        // (Nobody else in here asks for it.)
        assert_eq!(after(2 * HELD), (false, [0, 0]));
        time_calls();
        let (timed, [time, times]) = after(2 * HELD);
        assert!(timed && times >= 1 && time >= 2 * HELD.as_nanos() as u64);
    }

    #[test]
    fn what_went_on_in_a_frame_is_told_of_in_the_order_it_began_in() {
        let (from, ms) = (Instant::now() + Duration::from_secs(9), Duration::from_millis);
        let mut all = Spans::default();
        let mut one = |began: Instant, took, what| all.one(Span { began, over: began + ms(took), thread: "a".into(), what, detail: " x".into() });
        one(from + ms(7), 2, "late");
        one(from - ms(3), 5, "before it");
        one(from - ms(9), 4, "over by then");
        one(from + ms(30), 4, "after it");
        assert_eq!(all.between(from, from + ms(20)), " | -3.0+5.0 [a] before it x | 7.0+2.0 [a] late x");
        for _ in 0..Spans::MOST {
            all.one(Span { began: from + ms(40), over: from + ms(41), thread: "a".into(), what: "more", detail: String::new() });
        }
        assert_eq!((all.0.len(), all.between(from, from + ms(20))), (Spans::MOST, String::new()), "the oldest go");
    }

    #[test]
    fn a_long_frame_is_told_of_with_what_held_it_up() {
        let ms = Duration::from_millis;
        // (The sums are everybody's: other tests may add to them, so only what is told of the kinds used here is looked at.)
        let mut slow = Slow::default();
        slow.frame(1, ms(500), Duration::ZERO);
        assert!(slow.told().is_empty(), "nobody knows yet what is usual");
        spent(On::Programs, ms(7));
        slow.frame(2, ms(17), ms(16));
        assert!(slow.told().is_empty(), "a usual frame");
        // What was spent in the usual one is not the next one's.
        spent(On::Programs, ms(20));
        spent(On::Programs, ms(5));
        spent(On::Pages, Duration::from_micros(40));
        slow.frame(3, ms(48), ms(16));
        slow.frame(4, ms(70), ms(16));
        let told = slow.told();
        assert_eq!(told.len(), 2);
        assert!(told[0].starts_with("frame 4 took 70.0 ms and was over at "), "the longest comes first: {}", told[0]);
        assert!(!told[0].contains("graphics programs"), "{}", told[0]);
        assert!(told[1].contains("frame 3 took 48.0 ms") && told[1].contains("waiting for graphics programs 25.0 ms (2)"), "{}", told[1]);
        assert!(!told[1].contains("pages"), "too little for a word: {}", told[1]);
        assert!(slow.told().is_empty());
        // Only the longest few.
        (0..9).for_each(|i| slow.frame(10 + i, ms(40 + i), ms(16)));
        let told = slow.told();
        assert_eq!(told.len(), TOLD);
        assert!(told[0].starts_with("frame 18 ") && told[TOLD - 1].starts_with("frame 15 "));
    }

    #[test]
    fn a_frame_is_long_when_one_feels_it() {
        let ms = Duration::from_millis;
        assert!(!is_long(ms(30), ms(24)) && is_long(ms(40), ms(24)));
        // At many frames a second half as much again is still little.
        assert!(!is_long(ms(10), ms(5)) && is_long(ms(12), ms(5)));
        assert!(!is_long(ms(900), Duration::ZERO));
    }
}
