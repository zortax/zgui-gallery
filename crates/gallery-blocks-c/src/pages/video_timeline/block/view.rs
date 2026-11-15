//! The timeline's camera: how many pixels a frame takes and how far it is scrolled. The lanes
//! move by one `transform`, so scrolling lays nothing out; a zoom resizes the clips.

use zgui::prelude::*;

use super::data::FPS;
use super::editor::Editor;

/// The closest and the farthest zoom, in pixels a frame.
pub const MIN_PPF: f64 = 0.05;
pub const MAX_PPF: f64 = 16.0;
/// How much room the timeline leaves after its last clip, in frames.
const TAIL: i64 = 10 * FPS;

#[derive(Copy, Clone, PartialEq, Debug)]
pub struct View {
    /// Pixels a frame.
    pub ppf: f64,
    /// Pixels scrolled from the first frame.
    pub scroll: f64,
}

impl Default for View {
    fn default() -> Self {
        Self {
            ppf: 0.6,
            scroll: 0.0,
        }
    }
}

impl View {
    /// Where a frame is, in pixels from the left of the lanes.
    pub fn x(&self, frame: i64) -> f64 {
        frame as f64 * self.ppf - self.scroll
    }

    /// The frame under a point, in pixels from the left of the lanes.
    pub fn frame_at(&self, x: f64) -> f64 {
        (x + self.scroll) / self.ppf
    }

    /// The zoom as a slider position, 0 to 100, even steps in ratio.
    pub fn slider(&self) -> f64 {
        (self.ppf / MIN_PPF).ln() / (MAX_PPF / MIN_PPF).ln() * 100.0
    }

    pub fn ppf_at(slider: f64) -> f64 {
        MIN_PPF * (MAX_PPF / MIN_PPF).powf(slider / 100.0)
    }
}

impl Editor {
    /// The scrollable length of the timeline in pixels: past the last clip, and at least the
    /// width of the lanes.
    pub fn extent(self) -> f64 {
        let frames = self.duration.get() + TAIL;
        (frames as f64 * self.view.get().ppf).max(self.width.get())
    }

    fn clamp_scroll(self, scroll: f64, ppf: f64) -> f64 {
        let frames = self.duration.get_untracked() + TAIL;
        let max = (frames as f64 * ppf - self.width.get_untracked()).max(0.0);
        scroll.clamp(0.0, max)
    }

    /// Zooms to `ppf` keeping the frame under `anchor` (pixels from the left of the lanes)
    /// where it is: the pointer for the wheel, the playhead otherwise.
    pub fn zoom_to(self, ppf: f64, anchor: Option<f64>) {
        let view = self.view.get_untracked();
        let ppf = ppf.clamp(MIN_PPF, MAX_PPF);
        let anchor = anchor.unwrap_or_else(|| {
            let at = view.x(self.playhead.get_untracked());
            let width = self.width.get_untracked();
            if (0.0..=width).contains(&at) {
                at
            } else {
                width / 2.0
            }
        });
        let frame = view.frame_at(anchor);
        let scroll = self.clamp_scroll(frame * ppf - anchor, ppf);
        Editor::put(self.view, View { ppf, scroll });
    }

    pub fn zoom_by(self, factor: f64, anchor: Option<f64>) {
        self.zoom_to(self.view.get_untracked().ppf * factor, anchor);
    }

    /// Shows the whole timeline.
    pub fn fit(self) {
        let width = self.width.get_untracked();
        let frames = self.duration.get_untracked().max(FPS) as f64;
        let ppf = ((width - 24.0) / frames).clamp(MIN_PPF, MAX_PPF);
        Editor::put(self.view, View { ppf, scroll: 0.0 });
    }

    pub fn scroll_to(self, scroll: f64) {
        let view = self.view.get_untracked();
        let scroll = self.clamp_scroll(scroll, view.ppf);
        Editor::put(self.view, View { scroll, ..view });
    }

    pub fn scroll_by(self, dx: f64) {
        self.scroll_to(self.view.get_untracked().scroll + dx);
    }

    /// Pages the view along when the playhead leaves it, as it does while playing.
    pub fn follow(self) {
        let view = self.view.get_untracked();
        let width = self.width.get_untracked();
        let x = view.x(self.playhead.get_untracked());
        if x > width - 16.0 {
            self.scroll_by(x - 48.0);
        } else if x < 0.0 {
            self.scroll_by(x - width + 48.0);
        }
    }
}
