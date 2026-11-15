use std::rc::Rc;
use std::sync::Arc;

use zgui::prelude::*;
use zgui::vocab::Timestamp;

use super::frame::Frame;
use super::rect::Rect;
use super::squarify::Cell;
use super::usage::{Phase, Usage, Zoom};

/// How long the map takes to ease into a new layout, in seconds.
const EASE: f64 = 0.36;

impl Usage {
    /// Draws a new layout. After a jump (another folder, another size) and while a scan is
    /// adding entries every few frames, it is drawn as it is; after a deletion the cells ease
    /// into their new places.
    ///
    /// The map is a canvas, which CSS cannot animate, so a frame callback steps the drawing
    /// from each frame's timestamp until it arrives.
    pub(super) fn show(self, target: Arc<Vec<Cell>>) {
        let snap = self.snap.get_value()
            || self.phase.get_untracked() == Phase::Scanning
            || self.frame.with_untracked(|f| f.cells.is_empty());
        if snap {
            self.snap.set_value(false);
            self.motion.set_value(None);
            self.frame.set(Rc::new(Frame::settled(&target)));
            return;
        }
        let from = self.frame.get_untracked();
        if let Some(timers) = self.timers.get_value() {
            ease(self, timers, from, target, None);
        }
    }

    /// Shows the next layout without easing into it.
    pub(super) fn jump(self) {
        self.snap.set_value(true);
    }

    /// Starts a zoom: the map is put at `from` at once, then eased back to rest by the style
    /// sheet's transition on `transform`. The sunburst reads only the direction.
    ///
    /// A transition runs from the value the previous frame was styled with, so the starting
    /// transform has to be on screen for one frame before it is taken away. Two frame callbacks
    /// make sure of that, whichever point of a frame the request was made in.
    pub(super) fn zoom_from(self, from: String, deeper: bool) {
        self.zoom.set(Some(Zoom { from, deeper }));
        let Some(timers) = self.timers.get_value() else {
            self.zoom.set(None);
            return;
        };
        let again = timers.clone();
        let first = timers.request_frame(move |_| {
            let second = again.request_frame(move |_| self.zoom.set(None));
            self.zoom_frame.set_value(Some(second));
        });
        self.zoom_frame.set_value(Some(first));
    }

    /// A zoom into `cell`: the folder's own map starts out the size and place of its cell.
    pub(super) fn zoom_in_from(self, cell: Rect) {
        let (w, h) = self.stage_size.get_untracked();
        if w <= 0.0 || h <= 0.0 || cell.w <= 0.0 || cell.h <= 0.0 {
            return;
        }
        self.zoom_from(
            format!(
                "translate({:.2}px, {:.2}px) scale({:.5}, {:.5})",
                cell.x,
                cell.y,
                cell.w / w,
                cell.h / h
            ),
            true,
        );
    }

    /// A zoom out of `cell`: the parent's map starts magnified so that `cell`, where the folder
    /// left sits in it, fills the stage.
    pub(super) fn zoom_out_of(self, cell: Rect) {
        let (w, h) = self.stage_size.get_untracked();
        if w <= 0.0 || h <= 0.0 || cell.w <= 1.0 || cell.h <= 1.0 {
            return;
        }
        let (sx, sy) = (w / cell.w, h / cell.h);
        self.zoom_from(
            format!(
                "translate({:.2}px, {:.2}px) scale({sx:.5}, {sy:.5})",
                -cell.x * sx,
                -cell.y * sy
            ),
            false,
        );
    }
}

fn ease(
    usage: Usage,
    timers: Timers,
    from: Rc<Frame>,
    to: Arc<Vec<Cell>>,
    began: Option<Timestamp>,
) {
    let next = timers.clone();
    let handle = timers.request_frame(move |now| {
        let began = began.unwrap_or(now);
        let t = (now.saturating_since(began).as_secs_f64() / EASE).min(1.0);
        let eased = 1.0 - (1.0 - t).powi(3);
        let frame = if t >= 1.0 {
            Frame::settled(&to)
        } else {
            Frame::between(&from, &to, eased)
        };
        usage.frame.set(Rc::new(frame));
        if t < 1.0 {
            ease(usage, next, from, to, Some(began));
        }
    });
    usage.motion.set_value(Some(handle));
}
