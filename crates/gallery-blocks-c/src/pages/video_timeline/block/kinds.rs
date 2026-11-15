//! The small values the editor's state is made of: the tool, the bin's view, the proxy size,
//! the marks, and what a trim or a drag from the bin shows while it lasts.

use super::clip::Track;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Tool {
    Select,
    Razor,
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum BinView {
    List,
    Grid,
}

/// How much smaller than the timeline the viewer renders: 1, 2 or 4 times.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Proxy {
    Full,
    Half,
    Quarter,
}

impl Proxy {
    pub fn divisor(self) -> u32 {
        match self {
            Proxy::Full => 1,
            Proxy::Half => 2,
            Proxy::Quarter => 4,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Proxy::Full => "Full res",
            Proxy::Half => "Half res",
            Proxy::Quarter => "Quarter res",
        }
    }
}

/// The in and out marks, in timeline frames.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Default)]
pub struct Marks {
    pub mark_in: Option<i64>,
    pub mark_out: Option<i64>,
}

/// The length a trim is taking a clip to, shown beside the edge being dragged.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct TrimReadout {
    pub edge: i64,
    pub track: Track,
    pub delta: i64,
    pub len: i64,
}

/// Where a source dragged from the bin would land.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct Landing {
    pub media: usize,
    pub track: Track,
    pub start: i64,
    pub len: i64,
    /// The track its sound goes to, when it brings sound and that track is open.
    pub sound: Option<Track>,
    /// Shift is held: later clips move right to make room.
    pub insert: bool,
}

/// A source being dragged out of the bin, at a point inside the editor.
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct BinDrag {
    pub media: usize,
    pub x: f64,
    pub y: f64,
    pub landing: Option<Landing>,
}
