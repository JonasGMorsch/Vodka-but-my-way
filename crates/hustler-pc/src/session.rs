//! The renderer's lines for the log, for V7's readers of it.
use std::sync::atomic::{AtomicU8, Ordering::Relaxed};
use std::time::Duration;

pub(crate) const LOST: &str = "host GPU device removed";

pub(crate) fn room_for_programs(bytes: u32) {
    tracing::info!(bytes, "direct: room for programs, from the driver's profile");
}

/// Some seconds of play: each of their frames (milliseconds), all of them, their draws, and the card's memory in use, there, and beside it.
pub(crate) fn figures(times: &mut [f32], all: Duration, draws: u64, memory: Option<[u64; 3]>) {
    let Some(last) = times.len().checked_sub(1) else { return };
    times.sort_by(f32::total_cmp);
    let at = |hundredths: usize| times[(last * hundredths + 50) / 100];
    let n = times.len() as f64;
    let [used, room, beside] = memory.unwrap_or_default().map(|b| b >> 20);
    tracing::info!(
        "direct: {:.1} fps, median {:.1} ms, 95th {:.1}, 99th {:.1}, longest {:.1}, {:.0} draws a frame; card memory {used} of {room} MiB, {beside} beside it",
        n / all.as_secs_f64(), at(50), at(95), at(99), times[last], draws as f64 / n
    );
    if at_the_start_menu(n / all.as_secs_f64(), draws as f64 / n) {
        through_the_start_menu();
    }
}

/// The start menu waits for a key: even pictures of next to nothing. (Loading is uneven, the world has thousands of draws.)
fn at_the_start_menu(pictures: f64, draws: f64) -> bool {
    pictures > 50.0 && (1.0..60.0).contains(&draws)
}

/// `LARP_AUTO_ENTER=1` (test runs, as on the older path): the pads press A for the start menu, whatever window has the focus. At most six
/// times, and never once there is a world.
fn through_the_start_menu() {
    static LEFT: AtomicU8 = AtomicU8::new(6);
    let on = std::env::var("LARP_AUTO_ENTER").is_ok_and(|v| matches!(v.trim(), "1" | "on" | "true" | "yes"));
    if on && LEFT.fetch_update(Relaxed, Relaxed, |n| n.checked_sub(1)).is_ok() {
        tracing::info!("direct: A for the start menu (LARP_AUTO_ENTER)");
        larp_core::start_menu::waits();
    }
}

#[test]
fn the_start_menu_is_told_from_the_world() {
    assert!(at_the_start_menu(60.0, 13.0));
    assert!(!at_the_start_menu(36.0, 13.0) && !at_the_start_menu(60.0, 4000.0) && !at_the_start_menu(60.0, 0.0));
}
