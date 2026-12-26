//! `LARP_SUBMIT_EARLY=1` (off): the first lists of a title submission go to
//! a card with nothing left to run while the last ones are still translated.
//!
//! The title gives some thirty lists to one `ExecuteCommandLists`. The layer
//! thread (`crate::submitahead`) waits until every one is translated and sends
//! them together, so the card stands still although the first could run. With
//! this on, each time that thread wakes it looks whether the card has run all it
//! was sent ([`crate::host::Host::dry`]), and then sends the lists done from the
//! front on as a submission of their own: always a run from the first not sent
//! yet, on the thread and in the place the whole would have had.
//!
//! Kept whole: calls to the compute queue, calls that name a list twice (the
//! second naming runs the first's recording), calls to a queue that holds
//! something back, and from there on calls with a part that writes a texture
//! the title reads back without waiting (its copy belongs behind the whole
//! call, as in `crate::host::sendprep`). Nothing is sent early past a wait for a
//! memory value. At most [`MOST_PARTS`] a call.
//!
//! What cannot be known before the last lists are translated is whether
//! preparing them reads what the first ones write. Then that preparing waits for
//! the card, as between any two submissions. It is counted ([`blocked`]), and
//! where it happens to more than one part in four this turns itself off.
//!
//! Off: at 720p and 2.3 GHz the card ran dry within a call so seldom that parts
//! went out half a time a frame, 0.02 ms before the rest.
//!
//! The idea, the rules and the count are VIctory Bogdy 3.1.1's
//! `BOGDY_SUBMIT_EARLY` (GPL-3.0, ByBogdy), written anew for our submit-ahead
//! thread, which waits for the translation itself.

use std::cell::Cell;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};

/// Parts sent early in one call, at most: each costs a submission's fixed work.
pub(crate) const MOST_PARTS: u32 = 3;

pub(crate) fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| !cfg!(feature = "diagnostics") && std::env::var("LARP_SUBMIT_EARLY").is_ok_and(|v| v.trim() == "1"))
        && !GIVEN_UP.load(Relaxed)
}

/// Turned off for the run ([`blocked`]).
static GIVEN_UP: AtomicBool = AtomicBool::new(false);

const CALLS: usize = 0;
const PARTS: usize = 1;
const LISTS: usize = 2;
const LEAD_US: usize = 3;
const KEPT_READ: usize = 4;
const BLOCKED: usize = 5;
const N: usize = 6;
/// Since the last line.
static STATS: [AtomicU64; N] = [const { AtomicU64::new(0) }; N];
/// Since the start: parts sent early, and what came behind them and waited.
static ALL: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];

thread_local! {
    /// Parts of the call this thread is sending that went before.
    static BEFORE: Cell<u32> = const { Cell::new(0) };
}

/// Whether waiting for the card costs more than the early parts can bring.
fn too_often(sent: u64, blocked: u64) -> bool {
    sent >= 64 && blocked * 4 > sent
}

/// One call of the title's on the thread that sends it, until dropped.
pub(crate) struct Call {
    first: Option<std::time::Instant>,
}

impl Call {
    pub(crate) fn begin() -> Self {
        BEFORE.set(0);
        Call { first: None }
    }

    /// Whether another part may go before the rest is translated.
    pub(crate) fn may(&self) -> bool {
        BEFORE.get() < MOST_PARTS && !GIVEN_UP.load(Relaxed)
    }

    pub(crate) fn sent(&mut self, lists: usize) {
        BEFORE.set(BEFORE.get() + 1);
        ALL[0].fetch_add(1, Relaxed);
        STATS[PARTS].fetch_add(1, Relaxed);
        STATS[LISTS].fetch_add(lists as u64, Relaxed);
        self.first.get_or_insert_with(std::time::Instant::now);
    }

    /// Every list of the call is translated.
    pub(crate) fn translated(&mut self) {
        STATS[CALLS].fetch_add(1, Relaxed);
        if let Some(first) = self.first.take() {
            STATS[LEAD_US].fetch_add(first.elapsed().as_micros() as u64, Relaxed);
        }
    }
}

impl Drop for Call {
    fn drop(&mut self) {
        BEFORE.set(0);
    }
}

/// A part was kept back for a texture the title reads.
pub(crate) fn kept_read() {
    STATS[KEPT_READ].fetch_add(1, Relaxed);
}

/// Preparing the submission this thread runs waits for the card.
pub(crate) fn blocked() {
    if BEFORE.get() == 0 {
        return;
    }
    STATS[BLOCKED].fetch_add(1, Relaxed);
    let (sent, blocked) = (ALL[0].load(Relaxed), ALL[1].fetch_add(1, Relaxed) + 1);
    if too_often(sent, blocked) && !GIVEN_UP.swap(true, Relaxed) {
        tracing::warn!(
            sent, blocked,
            "submit early (LARP_SUBMIT_EARLY): the lists behind the early ones wait for the card too often; off for this run"
        );
    }
}

/// Beside submit ahead's line.
pub(crate) fn line(frames: f64) {
    let s: [u64; N] = std::array::from_fn(|i| STATS[i].swap(0, Relaxed));
    if s[CALLS] == 0 || frames <= 0.0 {
        return;
    }
    let per = |n: u64| n as f64 / frames;
    tracing::info!(
        "submit early (LARP_SUBMIT_EARLY), a frame over {frames:.0} frames: of {:.1} calls {:.2} parts ({:.1} lists) sent to \
         a card with nothing to run, {:.3} ms before the last list of their calls was translated; later parts that waited \
         for the card {:.2}; kept whole for a texture the title reads {:.2}",
        per(s[CALLS]), per(s[PARTS]), per(s[LISTS]), s[LEAD_US] as f64 / 1e3 / frames, per(s[BLOCKED]), per(s[KEPT_READ]),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turns_itself_off_only_when_more_than_a_quarter_waits() {
        assert!(!too_often(63, 63));
        assert!(!too_often(64, 16));
        assert!(too_often(64, 17));
    }

    #[test]
    fn a_call_sends_so_many_parts_at_most_and_the_next_starts_anew() {
        let mut call = Call::begin();
        for _ in 0..MOST_PARTS {
            assert!(call.may());
            call.sent(2);
        }
        assert!(!call.may());
        drop(call);
        assert!(Call::begin().may());
    }
}
