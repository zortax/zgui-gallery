//! Where things are on the timeline: the visible window of time, and the fixed rows of the
//! tracks. The canvases, the label layer, the overlays and the hit test all ask this file, so
//! they always agree.

use super::capture::Micros;
use super::data::THREADS;

/// The height of a track's header line, in CSS pixels.
pub const HEAD: f64 = 22.0;
/// The height of one nesting level.
pub const LANE: f64 = 18.0;
/// The narrowest span that gets a text label, in CSS pixels.
pub const LABEL_MIN: f64 = 44.0;

/// The part of the capture the timeline shows.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Window {
    pub start: Micros,
    pub end: Micros,
}

impl Window {
    pub fn len(self) -> Micros {
        self.end - self.start
    }

    /// Where time `t` is, in CSS pixels from the left edge of a timeline `width` wide.
    pub fn x(self, t: Micros, width: f64) -> f64 {
        (t - self.start) / self.len() * width
    }

    /// The time at `x` pixels from the left edge.
    pub fn t(self, x: f64, width: f64) -> Micros {
        self.start + x / width.max(1.0) * self.len()
    }
}

/// How tall a thread's track is.
pub fn track_height(thread: usize) -> f64 {
    HEAD + LANE * THREADS[thread].depth as f64
}

/// Where a thread's track starts.
pub fn track_top(thread: usize) -> f64 {
    (0..thread).map(track_height).sum()
}

/// Where a lane's spans are drawn from.
pub fn lane_top(thread: usize, depth: usize) -> f64 {
    track_top(thread) + HEAD + LANE * depth as f64
}

/// How tall all tracks are together.
pub fn tracks_height() -> f64 {
    (0..THREADS.len()).map(track_height).sum()
}

/// The thread and nesting level at `y` pixels from the top, or `None` over a header line.
pub fn lane_at(y: f64) -> Option<(usize, usize)> {
    let mut top = 0.0;
    for (thread, info) in THREADS.iter().enumerate() {
        let height = track_height(thread);
        if y >= top && y < top + height {
            let inside = y - top - HEAD;
            if inside < 0.0 {
                return None;
            }
            let depth = (inside / LANE) as usize;
            return (depth < info.depth).then_some((thread, depth));
        }
        top += height;
    }
    None
}

/// A span's box on screen: left and right clipped to the timeline, top, and whether any of it
/// is visible.
pub struct Placed {
    pub left: f64,
    pub right: f64,
    pub top: f64,
}

pub fn place(
    view: Window,
    width: f64,
    (start, end): (Micros, Micros),
    thread: usize,
    depth: usize,
) -> Option<Placed> {
    let (x0, x1) = (view.x(start, width), view.x(end, width));
    if x1 < 0.0 || x0 > width {
        return None;
    }
    Some(Placed {
        left: x0.max(0.0),
        right: x1.min(width),
        top: lane_top(thread, depth),
    })
}
