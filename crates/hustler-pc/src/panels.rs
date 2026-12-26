//! Panels over the picture, as the direct renderer's screen takes them. V7's own panels are drawn by its layer; until they are handed over here
//! there are none.
use std::sync::Arc;

/// A panel as it lies over a picture.
pub(crate) struct Pane {
    /// Its upper left corner in the picture.
    pub(crate) at: [u32; 2],
    pub(crate) size: [u32; 2],
    /// Row by row: blue in the lowest byte, green, red, and how much it covers. The colours are multiplied by that.
    pub(crate) texels: Vec<u32>,
}

pub(crate) fn over(_size: [u32; 2]) -> Vec<Arc<Pane>> {
    Vec::new()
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
