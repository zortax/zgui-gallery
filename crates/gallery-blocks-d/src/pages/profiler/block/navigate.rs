//! Moving the timeline's window: zooming around a point, panning, and gliding to a range.

use zgui::prelude::*;
use zgui::vocab::Timestamp;

use super::capture::{Micros, capture};
use super::geometry::Window;
use super::session::Session;

/// The shortest window the timeline zooms to: a few microseconds across the whole width.
const NARROWEST: Micros = 4.0;
/// How long a glide to a new range takes, in seconds.
const GLIDE: f64 = 0.28;

impl Session {
    /// The whole capture, with a little room on either side.
    pub fn full(self) -> Window {
        let pad = capture().duration * 0.004;
        Window {
            start: -pad,
            end: capture().duration + pad,
        }
    }

    /// Whether the view is as narrow as the timeline zooms. Tracks the view.
    pub fn zoomed_in_fully(self) -> bool {
        self.view.get().len() <= NARROWEST * 1.001
    }

    /// Whether the view shows the whole capture. Tracks the view.
    pub fn zoomed_out_fully(self) -> bool {
        self.view.get().len() >= self.full().len() * 0.999
    }

    /// Keeps a window inside the capture and no narrower than the narrowest zoom.
    fn clamp(self, view: Window) -> Window {
        let full = self.full();
        let len = view.len().clamp(NARROWEST, full.len());
        let start = view
            .start
            .clamp(full.start, (full.end - len).max(full.start));
        Window {
            start,
            end: start + len,
        }
    }

    /// Shows a window at once, stopping any glide in progress.
    pub fn set_view(self, view: Window) {
        self.glide.set_value(None);
        self.view.set(self.clamp(view));
    }

    /// Zooms by `factor` (below one zooms in) keeping time `at` where it is on screen.
    pub fn zoom_at(self, at: Micros, factor: f64) {
        let view = self.view.get_untracked();
        let share = (at - view.start) / view.len();
        let len = (view.len() * factor).clamp(NARROWEST, self.full().len());
        let start = at - share * len;
        self.set_view(Window {
            start,
            end: start + len,
        });
    }

    /// Zooms around the middle of the view, gliding.
    pub fn zoom(self, factor: f64) {
        let view = self.view.get_untracked();
        let mid = (view.start + view.end) / 2.0;
        let len = view.len() * factor;
        self.glide_to(Window {
            start: mid - len / 2.0,
            end: mid + len / 2.0,
        });
    }

    /// Moves the view by `dx` pixels of a timeline `width` wide, as a drag does.
    pub fn pan_from(self, origin: Window, dx: f64, width: f64) {
        let shift = dx / width.max(1.0) * origin.len();
        self.set_view(Window {
            start: origin.start - shift,
            end: origin.end - shift,
        });
    }

    pub fn fit(self) {
        self.glide_to(self.full());
    }

    /// Glides to show `start..end`, with a margin on both sides.
    pub fn show(self, start: Micros, end: Micros, margin: f64) {
        let pad = (end - start) * margin;
        self.glide_to(Window {
            start: start - pad,
            end: end + pad,
        });
    }

    /// Animates the view to `target`. The centre moves linearly and the width geometrically, so a
    /// deep zoom feels as even as a shallow one. A frame callback drives it, because the canvas
    /// redraw it causes is not something CSS can animate.
    pub fn glide_to(self, target: Window) {
        let to = self.clamp(target);
        let from = self.view.get_untracked();
        self.glide.set_value(None);
        if let Some(timers) = self.timers.get_value() {
            glide(self, timers, from, to, None);
        }
    }
}

fn glide(session: Session, timers: Timers, from: Window, to: Window, began: Option<Timestamp>) {
    let next = timers.clone();
    let handle = timers.request_frame(move |now| {
        let began = began.unwrap_or(now);
        let t = (now.saturating_since(began).as_secs_f64() / GLIDE).min(1.0);
        let eased = 1.0 - (1.0 - t).powi(3);
        let mid = |w: Window| (w.start + w.end) / 2.0;
        let centre = mid(from) + (mid(to) - mid(from)) * eased;
        let len = from.len() * (to.len() / from.len()).powf(eased);
        session.view.set(Window {
            start: centre - len / 2.0,
            end: centre + len / 2.0,
        });
        if t < 1.0 {
            glide(session, next, from, to, Some(began));
        }
    });
    session.glide.set_value(Some(handle));
}
