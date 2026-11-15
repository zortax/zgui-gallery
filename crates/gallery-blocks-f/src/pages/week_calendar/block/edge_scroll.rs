//! A drag held above or below the visible hours scrolls the grid, faster the further out the
//! pointer is, and the dragged event goes on following it.

use zgui::geom::{DevicePx, Point};
use zgui::prelude::*;
use zgui::vocab::Timestamp;

use super::planner::Planner;
use super::week_head::HEAD_H;

/// CSS pixels a second, for every pixel the pointer is past the edge.
const SPEED: f32 = 12.0;
/// How far past the edge still speeds the scroll up.
const REACH: f32 = 80.0;

impl Planner {
    /// Starts scrolling when a drag has left the visible hours. The frames stop by themselves
    /// once the pointer is back over them or let go.
    pub(super) fn scroll_past_edge(self) {
        if self.edge_scroll.with_value(Option::is_some) {
            return;
        }
        let (_, y) = self.pointer.get_value();
        if self.past_edge(y) != 0.0 {
            self.next_scroll_frame(None);
        }
    }

    /// Asks for the next frame, scrolls by the time that really passed, and asks again.
    fn next_scroll_frame(self, last: Option<Timestamp>) {
        let Some(timers) = self.timers.with_value(Clone::clone) else {
            return;
        };
        let frame = timers.request_frame(move |now| {
            let (x, y) = self.pointer.get_value();
            let dy = self.past_edge(y);
            if dy == 0.0 || !self.is_pressed() {
                self.edge_scroll.set_value(None);
                return;
            }
            let dt = last.map_or(0.0, |last| {
                now.saturating_since(last).as_secs_f32().min(0.05)
            });
            let scale = self.port.scale();
            self.scroll_to(self.port.scroll_offset().y.0 / scale + dy * SPEED * dt);
            // The pointer has not moved, but the hours under it have.
            self.drag(x, y);
            self.next_scroll_frame(Some(now));
        });
        self.edge_scroll.set_value(Some(frame));
    }

    /// How far a window position is above the visible hours (negative) or below them.
    fn past_edge(self, y: f32) -> f32 {
        let Some(bounds) = self.port.window_bounds() else {
            return 0.0;
        };
        let scale = self.port.scale();
        let top = bounds.origin.y.0 / scale + HEAD_H;
        let bottom = (bounds.origin.y.0 + bounds.size.height.0) / scale;
        if y < top {
            (y - top).max(-REACH)
        } else if y > bottom {
            (y - bottom).min(REACH)
        } else {
            0.0
        }
    }

    pub(super) fn scroll_to(self, y: f32) {
        let scale = self.port.scale();
        let to = Point::new(DevicePx(0.0), DevicePx(y.max(0.0) * scale));
        self.port
            .scroll_to(ScrollTarget::Offset(to), ScrollBehavior::Instant);
    }
}
