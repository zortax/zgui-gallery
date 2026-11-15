//! Moving around the table, and searching by keystroke.

use zgui::geom::{DevicePx, Point};
use zgui::prelude::*;

use super::chord::Stroke;
use super::keymap::{HEAD_H, Keymap, ROW_H, SearchMode};

impl Keymap {
    /// Puts the arrow keys on a row and scrolls it into view.
    pub fn select(self, id: u32) {
        self.cursor.set(Some(id));
        self.reveal(id);
    }

    /// Moves the active row by `delta` rows, stopping at either end.
    pub fn step(self, delta: isize) {
        let next = self.listing.with_untracked(|l| {
            let last = l.order.len().checked_sub(1)?;
            let at = self
                .cursor
                .get_untracked()
                .and_then(|id| l.at.get(&id).copied());
            let to = match at {
                Some(at) => at.saturating_add_signed(delta).min(last),
                None if delta < 0 => last,
                None => 0,
            };
            Some(l.order[to])
        });
        if let Some(id) = next {
            self.select(id);
        }
    }

    /// How many rows fit in the table's port, for Page Up and Page Down.
    pub fn page(self) -> isize {
        let position = self.port.scroll_position();
        let height = position.scrollport.height.0 / self.port.scale() - HEAD_H;
        ((height / ROW_H).floor() as isize - 1).max(1)
    }

    /// Scrolls the table as little as it takes to show a row clear of the sticky headings.
    pub fn reveal(self, id: u32) {
        let Some(at) = self.listing.with_untracked(|l| l.at.get(&id).copied()) else {
            return;
        };
        let scale = self.port.scale();
        let position = self.port.scroll_position();
        let (top, view) = (
            position.offset.y.0 / scale,
            position.scrollport.height.0 / scale,
        );
        let y = at as f32 * ROW_H;
        let to = if y < top {
            y
        } else if y + ROW_H > top + view - HEAD_H {
            y + ROW_H - view + HEAD_H
        } else {
            return;
        };
        let to = Point::new(DevicePx(0.0), DevicePx(to.max(0.0) * scale));
        self.port
            .scroll_to(ScrollTarget::Offset(to), ScrollBehavior::Instant);
    }

    /// Selects a row from somewhere else (the key panel), clearing a search that hides it,
    /// and gives the table the focus.
    pub fn focus_row(self, id: u32) {
        if self.listing.with_untracked(|l| !l.at.contains_key(&id)) {
            self.query.set(String::new());
            self.search_keys.set(Vec::new());
            self.search_mode.set(SearchMode::Text);
            self.mod_filter.set(Vec::new());
            self.user_only.set(false);
        }
        self.cursor.set(Some(id));
        self.port.focus();
        self.reveal(id);
    }

    // ---- searching by keystroke --------------------------------------------------------------

    pub fn set_search_mode(self, mode: SearchMode) {
        self.search_mode.set(mode);
        if mode == SearchMode::Text {
            self.search_keys.set(Vec::new());
        }
    }

    /// Takes a stroke into the keystroke search. After a stroke that begins two-stroke
    /// keybindings the next one narrows to those; otherwise each stroke starts a new search.
    pub fn search_record(self, stroke: Stroke) {
        let begins = |first: Stroke| {
            self.rows.with_untracked(|rows| {
                rows.iter().any(|r| {
                    r.chord
                        .is_some_and(|c| c.second.is_some() && c.first == first)
                })
            })
        };
        self.search_keys.update(|keys| match keys.as_slice() {
            [first] if begins(*first) => keys.push(stroke),
            _ => *keys = vec![stroke],
        });
    }
}
