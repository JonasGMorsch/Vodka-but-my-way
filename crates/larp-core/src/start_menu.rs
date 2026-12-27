//! The start menu waits for a button. In test runs (`LARP_AUTO_ENTER`) the renderer, which sees that it does, says so here, and the pads, which the
//! title asks, press it.
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::{SystemTime, UNIX_EPOCH};

static SAID: AtomicU64 = AtomicU64::new(0);

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

/// It waits now.
pub fn waits() {
    SAID.store(now(), Relaxed);
}

/// The button is down: for 0.4 s after [`waits`].
pub fn pressed() -> bool {
    let said = SAID.load(Relaxed);
    said != 0 && now().saturating_sub(said) < 400
}
