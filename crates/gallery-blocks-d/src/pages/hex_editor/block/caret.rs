use zgui::geom::{DevicePx, Point};
use zgui::prelude::*;

use super::data::ROW_BYTES;
use super::doc::{HexDoc, ROW};

/// Moving the caret and the selection, and keeping them in view.
impl HexDoc {
    /// Puts the caret on `offset`. With `extend` the selection grows from its anchor; without, it
    /// collapses onto the caret.
    pub fn place(self, offset: usize, extend: bool) {
        let offset = offset.min(self.len() - 1);
        if self.cursor.get_untracked() != offset {
            self.cursor.set(offset);
        }
        if !extend && self.anchor.get_untracked() != offset {
            self.anchor.set(offset);
        }
        if self.nibble.get_untracked() != 0 {
            self.nibble.set(0);
        }
    }

    /// Moves the caret by `by` bytes and keeps it in view.
    pub fn step(self, by: isize, extend: bool) {
        let at = self.cursor.get_untracked().saturating_add_signed(by);
        self.place(at, extend);
        self.reveal(false);
    }

    /// Selects `start..start + len` and brings it into view.
    pub fn select_range(self, start: usize, len: usize) {
        self.place(start, false);
        self.place(start + len.max(1) - 1, true);
        self.reveal_offset(start, true);
    }

    pub fn select_all(self) {
        self.anchor.set(0);
        self.cursor.set(self.len() - 1);
        self.nibble.set(0);
    }

    /// Scrolls the grid so the caret's row is visible, or centred.
    pub fn reveal(self, centre: bool) {
        self.reveal_offset(self.cursor.get_untracked(), centre);
    }

    fn reveal_offset(self, offset: usize, centre: bool) {
        // Scroll positions are in device pixels; the row height is in CSS pixels.
        let scale = self.port.scale();
        let position = self.port.scroll_position();
        let port = position.scrollport.height.0 / scale;
        let now = position.offset.y.0 / scale;
        let top = (offset / ROW_BYTES) as f32 * ROW;
        let to = if centre {
            top - (port - ROW) / 2.0
        } else if top < now {
            top
        } else if top + ROW > now + port {
            top + ROW - port
        } else {
            return;
        };
        let to = Point::new(DevicePx(0.0), DevicePx(to.max(0.0) * scale));
        self.port
            .scroll_to(ScrollTarget::Offset(to), ScrollBehavior::Instant);
    }
}
