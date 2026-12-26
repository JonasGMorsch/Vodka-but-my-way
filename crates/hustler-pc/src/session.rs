//! The renderer's lines for the log, for V7's readers of it.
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
}
