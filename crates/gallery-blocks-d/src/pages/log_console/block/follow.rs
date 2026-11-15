use zgui::geom::{DevicePx, Point};
use zgui::prelude::*;

use super::console::{Console, ROW};
use super::scope::{ALL_LEVELS, Range, Scope};

/// How many rows at the bottom of the list the "new lines" pill covers.
const PILL_ROWS: f32 = 2.0;

/// Following the newest line, and moving through the list.
impl Console {
    /// Scrolls to the newest line. The scroll is carried out after the next layout, so lines
    /// appended in the same flush are already counted in the extent it clamps to.
    pub fn stick(self) {
        let end = Point::new(DevicePx(0.0), DevicePx(1.0e9));
        self.port
            .scroll_to(ScrollTarget::Offset(end), ScrollBehavior::Instant);
    }

    /// Starts following again: what the "new lines" pill and End do.
    pub fn resume(self) {
        self.following.set(true);
        self.unseen.set(0);
        self.stick();
    }

    /// The list scrolled. Leaving the bottom stops following, and coming back to it starts
    /// again, which is how every terminal and log viewer behaves.
    pub fn scrolled(self, offset: f32, content: f32, port: f32) {
        let at_bottom = offset + port >= content - 2.0;
        let following = self.following.get_untracked();
        if following && !at_bottom {
            self.following.set(false);
            self.unseen.set(0);
        } else if !following && at_bottom {
            self.resume();
        }
    }

    /// Where the selected line sits in the scrollport, in CSS pixels from its top, while it is
    /// on screen. Taken before the filters change, so `settle` can keep it there.
    pub(super) fn anchor(self) -> Option<f32> {
        let at = self
            .selected
            .get_untracked()
            .and_then(|id| self.position_of(id))?;
        let (top, port) = self.viewport();
        let y = at as f32 * ROW - top;
        (y > -ROW && y < port).then_some(y)
    }

    /// After the filters change. A selected line that was on screen stays where it was on
    /// screen, and the lines around it change; otherwise the view goes back to the newest line
    /// when it was following, or to the selected line.
    pub(super) fn settle(self, anchor: Option<f32>) {
        let at = self
            .selected
            .get_untracked()
            .and_then(|id| self.position_of(id));
        match (at, anchor) {
            (Some(at), Some(y)) => self.hold(at, y),
            _ if self.following.get_untracked() => self.stick(),
            (Some(at), None) => self.reveal(at, true),
            (None, _) => {}
        }
    }

    /// Scrolls so the row at `at` is `y` pixels below the top of the scrollport. Unless that
    /// is the end of the list, the view stops following, so the next line does not take it away.
    fn hold(self, at: usize, y: f32) {
        let (_, port) = self.viewport();
        let end = (self.visible.with_untracked(Vec::len) as f32 * ROW - port).max(0.0);
        let to = (at as f32 * ROW - y).clamp(0.0, end);
        if to < end - 2.0 {
            self.following.set(false);
        }
        self.scroll_css(to);
    }

    /// The scroll offset and the scrollport's height, in CSS pixels, from the last frame.
    fn viewport(self) -> (f32, f32) {
        let scale = self.port.scale();
        let position = self.port.scroll_position();
        (
            position.offset.y.0 / scale,
            position.scrollport.height.0 / scale,
        )
    }

    fn scroll_css(self, to: f32) {
        let to = Point::new(DevicePx(0.0), DevicePx(to.max(0.0) * self.port.scale()));
        self.port
            .scroll_to(ScrollTarget::Offset(to), ScrollBehavior::Instant);
    }

    /// Where the line with this id sits in the list, if the list shows it.
    pub fn position_of(self, id: u32) -> Option<usize> {
        self.visible.with_untracked(|v| v.binary_search(&id).ok())
    }

    /// The first row in view.
    pub fn top_row(self) -> usize {
        (self.viewport().0 / ROW).floor() as usize
    }

    /// How many rows fit in the scrollport.
    pub fn page_rows(self) -> usize {
        ((self.viewport().1 / ROW).floor() as usize).max(1)
    }

    /// Scrolls so the row at `at` is in view, or centred. While the view is scrolled back the
    /// "new lines" pill floats over the bottom rows, so a row is only in view above it.
    pub fn reveal(self, at: usize, centre: bool) {
        let (now, port) = self.viewport();
        let clear = if self.following.get_untracked() {
            port
        } else {
            port - PILL_ROWS * ROW
        };
        let top = at as f32 * ROW;
        let to = if centre {
            top - (port - ROW) / 2.0
        } else if top < now {
            top
        } else if top + ROW > now + clear {
            top + ROW - clear
        } else {
            return;
        };
        self.scroll_css(to);
    }

    /// Selects a line the user pressed. The next Enter in search goes on from here.
    pub fn pick(self, id: u32) {
        if self.selected.get_untracked() != Some(id) {
            self.selected.set(Some(id));
        }
        self.found.set(None);
    }

    /// Moves the selection by `by` rows and keeps it in view.
    pub fn step(self, by: isize) {
        let from = self
            .selected
            .get_untracked()
            .and_then(|id| self.position_of(id));
        let at = match from {
            Some(at) => at.saturating_add_signed(by),
            // With nothing selected, the first step lands on the edge of the view it points to.
            None if by < 0 => (self.top_row() + self.page_rows()).saturating_sub(1),
            None => self.top_row(),
        };
        self.select_at(at);
    }

    /// Selects the row at `at`, or the last row, and keeps it in view.
    pub fn select_at(self, at: usize) {
        let len = self.visible.with_untracked(Vec::len);
        if len == 0 {
            return;
        }
        let at = at.min(len - 1);
        self.pick(self.visible.with_untracked(|v| v[at]));
        self.reveal(at, false);
    }

    /// Shows the line among everything logged around it: every source, every level, the
    /// whole boot, with the line selected in the middle of the list.
    pub fn show_around(self, id: u32) {
        self.following.set(false);
        self.selected.set(Some(id));
        self.scope.set(Scope::All);
        self.levels.set(ALL_LEVELS);
        self.range.set(Range::Boot);
        self.since.set(0);
        self.rebuild();
    }
}
