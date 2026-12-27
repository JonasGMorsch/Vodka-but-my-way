//! The end of the game, as the direct renderer asks for it. What has to be on disk first and what the gamepads do is V7's
//! (`larp_hle::modules::lifecycle`), which tells us how to end.
use std::sync::OnceLock;

/// Ends the game in good order, with this code.
static LEAVE: OnceLock<fn(i32)> = OnceLock::new();

pub(super) fn by(leave: fn(i32)) {
    let _ = LEAVE.set(leave);
}

fn leave(code: i32) {
    if let Some(leave) = LEAVE.get() {
        leave(code);
    }
}

/// The player wants it, or a test is over.
pub fn end(why: &str) {
    tracing::info!("the game ends: {why}");
    leave(0);
}

/// At once, with nothing to save (a run that only compiles).
pub(crate) fn gone(code: u32) -> ! {
    std::process::exit(code as i32)
}

/// The card is gone, and nothing can be drawn any more.
pub(crate) fn lost(what: &str) -> ! {
    tracing::error!("{}: {what}", crate::session::LOST);
    leave(1);
    std::process::exit(1)
}
