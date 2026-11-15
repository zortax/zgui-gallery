//! A drag held past the edge of the cells scrolls the grid, faster the further out the pointer
//! is, and the selection goes on growing under it.

use zgui::prelude::*;
use zgui::vocab::Timestamp;

use super::book::{Book, GUTTER_W, HEAD_H, Press};

/// CSS pixels a second, for every pixel the pointer is past the edge.
const SPEED: f32 = 14.0;
/// How far past the edge still speeds the scroll up.
const REACH: f32 = 96.0;

impl Book {
    /// Starts scrolling when a drag has left the cells. The frames stop by themselves once the
    /// pointer is back over the cells or let go.
    pub(super) fn scroll_past_edge(self) {
        if self.edge_scroll.with_value(Option::is_some) {
            return;
        }
        let (x, y) = self.pointer.get_value();
        if self.past_edge(x, y) != (0.0, 0.0) {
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
            let (dx, dy) = self.past_edge(x, y);
            if (dx, dy) == (0.0, 0.0) || !self.is_pressed() {
                self.edge_scroll.set_value(None);
                return;
            }
            let dt = last.map_or(0.0, |last| {
                now.saturating_since(last).as_secs_f32().min(0.05)
            });
            let scale = self.port.scale();
            let offset = self.port.scroll_offset();
            self.scroll_to(
                offset.x.0 / scale + dx * SPEED * dt,
                offset.y.0 / scale + dy * SPEED * dt,
            );
            // The pointer has not moved, but the cells under it have.
            self.drag(x, y);
            self.next_scroll_frame(Some(now));
        });
        self.edge_scroll.set_value(Some(frame));
    }

    /// How far a window position is past the visible cells, on each axis the press drags along:
    /// negative to the left of them or above, positive to the right or below.
    fn past_edge(self, x: f32, y: f32) -> (f32, f32) {
        let Some(bounds) = self.port.window_bounds() else {
            return (0.0, 0.0);
        };
        let scale = self.port.scale();
        let port = self.port.scroll_position().scrollport;
        let (left, top) = (bounds.origin.x.0 / scale, bounds.origin.y.0 / scale);
        let past = |at: f32, from: f32, to: f32| {
            if at < from {
                (at - from).max(-REACH)
            } else if at > to {
                (at - to).min(REACH)
            } else {
                0.0
            }
        };
        // The cells start after the sticky row numbers and under the sticky letters.
        let dx = past(x, left + GUTTER_W, left + port.width.0 / scale);
        let dy = past(y, top + HEAD_H, top + port.height.0 / scale);
        match self.press.get_value() {
            Some(Press::Columns) => (dx, 0.0),
            Some(Press::Rows) => (0.0, dy),
            Some(_) => (dx, dy),
            None => (0.0, 0.0),
        }
    }
}
