use zgui::geom::{DevicePx, Point};
use zgui::prelude::*;

use super::tree::{TREE_ROW, Tree};

/// Walking the tree with the keyboard, and keeping the selected row in view.
impl Tree {
    /// Moves the selection by `by` shown rows.
    pub fn step(self, by: isize) {
        let rows = self.rows.get_untracked();
        if rows.is_empty() {
            return;
        }
        let now = self
            .selected
            .get_untracked()
            .and_then(|s| rows.iter().position(|r| r.entry == s));
        let at = now.map_or(0, |n| n.saturating_add_signed(by).min(rows.len() - 1));
        self.selected.set(Some(rows[at].entry));
        self.reveal(at);
    }

    /// Right opens a closed node, then walks into it; Left closes an open one, then walks out.
    pub fn sideways(self, right: bool) {
        let Some(sel) = self.selected.get_untracked() else {
            return;
        };
        let (open, has_children, parent) = (
            self.rows
                .get_untracked()
                .iter()
                .any(|r| r.entry == sel && r.open),
            self.entries.with_value(|all| all[sel].has_children),
            self.entries.with_value(|all| all[sel].parent),
        );
        match (right, open, has_children) {
            (true, false, true) => self.set_open(sel, true),
            (true, true, _) => self.step(1),
            (false, true, _) => self.set_open(sel, false),
            (false, false, _) => {
                if let Some(parent) = parent {
                    self.selected.set(Some(parent));
                    if let Some(at) = self.position_untracked(parent) {
                        self.reveal(at);
                    }
                }
            }
            _ => {}
        }
    }

    fn position_untracked(self, entry: usize) -> Option<usize> {
        self.rows
            .with_untracked(|rows| rows.iter().position(|r| r.entry == entry))
    }

    /// Scrolls the row at `at` into view.
    fn reveal(self, at: usize) {
        let scale = self.port.scale().max(0.01);
        let position = self.port.scroll_position();
        let (now, port) = (
            position.offset.y.0 / scale,
            position.scrollport.height.0 / scale,
        );
        let top = at as f32 * TREE_ROW;
        let to = if top < now {
            top
        } else if top + TREE_ROW > now + port {
            top + TREE_ROW - port
        } else {
            return;
        };
        let to = Point::new(DevicePx(0.0), DevicePx(to * scale));
        self.port
            .scroll_to(ScrollTarget::Offset(to), ScrollBehavior::Instant);
    }
}
