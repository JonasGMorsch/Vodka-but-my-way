//! `larp_gpu::draw::tablebench` alone: ns a table, off the game.
fn main() {
    #[cfg(all(windows, feature = "replay"))]
    larp_gpu::tablebench::run();
}
