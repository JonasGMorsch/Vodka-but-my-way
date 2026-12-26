//! Panels over the picture: V7 draws them, the direct renderer's screen blends them ([`crate::system::Game::panels`]).
use std::sync::{Arc, OnceLock};

/// A panel as it lies over a picture.
pub(crate) use larp_overlay::Flat as Pane;

pub(crate) static OVER: OnceLock<fn([u32; 2]) -> Vec<Arc<Pane>>> = OnceLock::new();

pub(crate) fn over(size: [u32; 2]) -> Vec<Arc<Pane>> {
    OVER.get().map_or_else(Vec::new, |over| over(size))
}

/// The window shown while pipelines are compiled before play: the log says how far it is instead.
pub(crate) mod waiting {
    use std::time::Duration;

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    #[allow(dead_code)]
    pub(crate) enum Wish {
        Wait,
        GoOn,
        End,
    }

    pub(crate) fn open() -> bool {
        false
    }
    pub(crate) fn at(_part: f32, _left: Option<Duration>) {}
    pub(crate) fn wish() -> Wish {
        Wish::Wait
    }
    pub(crate) fn begins() {}
    pub(crate) fn over() {}
}
