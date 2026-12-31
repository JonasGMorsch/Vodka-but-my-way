//! Switches that can be turned while the game runs, so that one start of it compares both ways, lap after lap on the same route: with the same memory,
//! the same files at hand and the same clock. For tests only: without `LARP_PC_LIVE` each is read once, as any other.
//!
//! `LARP_PC_LIVE=<file>`: lines of `NAME=number`, looked at four times a second when the file has changed. A name that is not in it any more is what
//! the environment says again.
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, SystemTime};

/// Nobody has asked for it yet, and: nobody has said anything of it.
const UNREAD: u64 = u64::MAX;
const UNSAID: u64 = u64::MAX - 1;

/// One switch, a number.
pub struct Live {
    name: &'static str,
    now: AtomicU64,
}

/// Those somebody has asked for.
static ALL: Mutex<Vec<&'static Live>> = Mutex::new(Vec::new());

/// What the file said last: for those nobody had asked for by then. (12/27/2026: without it the first lap of a session was always as the environment says.)
static SAID: Mutex<String> = Mutex::new(String::new());

fn number(text: &str) -> Option<u64> {
    text.trim().parse().ok().filter(|&n| n < UNSAID)
}

impl Live {
    pub const fn new(name: &'static str) -> Live {
        Live { name, now: AtomicU64::new(UNREAD) }
    }

    /// What it is set to; none: nothing, or no number.
    #[inline]
    pub fn get(&'static self) -> Option<u64> {
        let n = match self.now.load(Relaxed) {
            UNREAD => self.first(),
            n => n,
        };
        (n != UNSAID).then_some(n)
    }

    #[cfg(test)]
    pub(crate) fn set(&'static self, to: u64) {
        self.now.store(to, Relaxed);
    }

    #[cold]
    fn first(&'static self) -> u64 {
        let mut all = ALL.lock().unwrap_or_else(PoisonError::into_inner);
        if self.now.load(Relaxed) == UNREAD {
            let said = SAID.lock().unwrap_or_else(PoisonError::into_inner);
            let to = lines(&said).rev().find(|(name, _)| *name == self.name).map_or_else(|| self.said(), |(_, n)| n);
            self.now.store(to, Relaxed);
            all.push(self);
        }
        self.now.load(Relaxed)
    }

    fn said(&self) -> u64 {
        std::env::var(self.name).ok().and_then(|v| number(&v)).unwrap_or(UNSAID)
    }
}

fn lines(text: &str) -> impl DoubleEndedIterator<Item = (&str, u64)> {
    text.lines().filter_map(|l| l.split_once('=')).filter_map(|(name, n)| Some((name.trim(), number(n)?)))
}

/// Sets all switches by the lines of a file; what changed, for the log.
fn set(text: &str) -> Vec<String> {
    let lines: Vec<(&str, u64)> = lines(text).collect();
    let all = ALL.lock().unwrap_or_else(PoisonError::into_inner);
    text.clone_into(&mut SAID.lock().unwrap_or_else(PoisonError::into_inner));
    all.iter()
        .filter_map(|l| {
            let to = lines.iter().rev().find(|(name, _)| *name == l.name).map_or_else(|| l.said(), |(_, n)| *n);
            (l.now.swap(to, Relaxed) != to).then(|| if to == UNSAID { format!("{} not set", l.name) } else { format!("{}={to}", l.name) })
        })
        .collect()
}

/// Looks at the file for good. (A thread of its own.)
pub(super) fn watch(file: &Path) {
    let mut seen: Option<SystemTime> = None;
    loop {
        std::thread::sleep(Duration::from_millis(250));
        look(file, &mut seen);
    }
}

/// Once: turns what the file says, if it is another file than the one `seen`.
fn look(file: &Path, seen: &mut Option<SystemTime>) {
    let when = std::fs::metadata(file).and_then(|m| m.modified()).ok();
    if when.is_some() && when != *seen
        && let Ok(text) = std::fs::read_to_string(file)
    {
        *seen = when;
        // (Not inside the line for the log: a run at play logs warnings only, and what such a line says is not even worked out then. Until 12/31/2026
        // no switch turned while somebody played, and two comparisons said "no difference".)
        let changed = set(&text);
        tracing::info!("live switches: {}", changed.join(", "));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// There is one file for all switches: these tests write it one at a time.
    static FILE: Mutex<()> = Mutex::new(());

    #[test]
    fn a_switch_asked_for_late_is_as_the_file_said_before() {
        let _one = FILE.lock().unwrap_or_else(PoisonError::into_inner);
        static LATE: Live = Live::new("LARP_PC_TEST_LIVE_LATE");
        set("LARP_PC_TEST_LIVE_LATE=0");
        assert_eq!(LATE.get(), Some(0));
        set("");
        assert_eq!(LATE.get(), None);
    }

    /// As at play: nobody listens to what the log says of it.
    #[test]
    fn a_switch_turns_where_nothing_is_logged() {
        let _one = FILE.lock().unwrap_or_else(PoisonError::into_inner);
        static QUIET: Live = Live::new("LARP_PC_TEST_LIVE_QUIET");
        assert_eq!(QUIET.get(), None);
        let file = std::env::temp_dir().join(format!("larp-live-{}.txt", std::process::id()));
        std::fs::write(&file, "LARP_PC_TEST_LIVE_QUIET=6\n").unwrap();
        let mut seen = None;
        tracing::subscriber::with_default(tracing::subscriber::NoSubscriber::default(), || look(&file, &mut seen));
        std::fs::remove_file(&file).unwrap();
        assert_eq!((QUIET.get(), seen.is_some()), (Some(6), true));
        set("");
    }

    #[test]
    fn a_switch_follows_the_file_and_falls_back() {
        let _one = FILE.lock().unwrap_or_else(PoisonError::into_inner);
        static ONE: Live = Live::new("LARP_PC_TEST_LIVE_ONE");
        static TWO: Live = Live::new("LARP_PC_TEST_LIVE_TWO");
        assert_eq!((ONE.get(), TWO.get()), (None, None));
        let mut changed = set("LARP_PC_TEST_LIVE_ONE = 0\nsomething else\nLARP_PC_TEST_LIVE_TWO=16\nLARP_PC_TEST_LIVE_TWO=x");
        changed.sort();
        assert_eq!(changed, ["LARP_PC_TEST_LIVE_ONE=0", "LARP_PC_TEST_LIVE_TWO=16"]);
        assert_eq!((ONE.get(), TWO.get()), (Some(0), Some(16)));
        assert_eq!(set("LARP_PC_TEST_LIVE_TWO=16"), ["LARP_PC_TEST_LIVE_ONE not set"]);
        assert_eq!((ONE.get(), TWO.get()), (None, Some(16)));
        assert_eq!(set("").len(), 1);
    }
}
