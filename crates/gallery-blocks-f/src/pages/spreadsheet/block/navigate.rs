//! Moving around the workbook: the active cell, the selection, scrolling and sheets.

use std::collections::HashMap;

use zgui::geom::{DevicePx, Point};
use zgui::prelude::*;

use super::addr::{Addr, Area, COLS, ROWS};
use super::book::{Book, GUTTER_W, HEAD_H, Press, ROW_H};
use super::model::{DEFAULT_WIDTH, SheetData};

impl Book {
    /// Makes `at` the active cell. With `extend`, the selection grows to it from the anchor.
    pub fn select(self, at: Addr, extend: bool) {
        self.cursor.set(at);
        if !extend {
            self.anchor.set(at);
        }
        self.reveal(at);
    }

    /// The arrow keys, Tab and Enter.
    pub fn move_by(self, dc: i32, dr: i32, extend: bool) {
        self.select(self.cursor.get_untracked().step(dc, dr), extend);
    }

    /// Ctrl and an arrow: to the far edge of the block of filled cells, or of the sheet.
    pub fn jump(self, dc: i32, dr: i32, extend: bool) {
        let sheet = self.active.get_untracked();
        let filled = |at: Addr| {
            self.sheets
                .with_untracked(|s| !s[sheet].input(at).is_empty())
        };
        let mut at = self.cursor.get_untracked();
        let mut next = at.step(dc, dr);
        // From a filled cell into a filled one: run to the last filled cell. Otherwise run to
        // the next filled one.
        let along = filled(at) && filled(next);
        while next != at && filled(next) == along {
            at = next;
            next = at.step(dc, dr);
        }
        if !along && next != at {
            at = next;
        }
        self.select(at, extend);
    }

    pub fn select_all(self) {
        self.anchor.set(Addr::new(COLS - 1, ROWS - 1));
        self.cursor.set(Addr::new(0, 0));
    }

    /// Whole columns from `from` to `to`; the active cell is at the top of `to`.
    pub fn select_columns(self, from: u16, to: u16) {
        self.anchor.set(Addr::new(from, ROWS - 1));
        self.cursor.set(Addr::new(to, 0));
    }

    /// Whole rows from `from` to `to`; the active cell is at the start of `to`.
    pub fn select_rows(self, from: u32, to: u32) {
        self.anchor.set(Addr::new(COLS - 1, from));
        self.cursor.set(Addr::new(0, to));
    }

    /// Goes to what was typed in the name box: `D200` or `B4:D9`.
    pub fn go_to(self, text: &str) -> bool {
        let (from, to) = text.split_once(':').unwrap_or((text, text));
        let (Some(from), Some(to)) = (Addr::parse(from), Addr::parse(to)) else {
            return false;
        };
        self.select(to, false);
        self.anchor.set(from);
        self.reveal(from);
        true
    }

    // ---- pointer ---------------------------------------------------------------------------

    /// The cell under a window position, in CSS pixels. A position past an edge of the sheet
    /// answers the cell at that edge, so a drag can run off the grid and keep selecting.
    pub fn cell_at(self, x: f32, y: f32) -> Option<Addr> {
        let scale = self.canvas.scale();
        let bounds = self.canvas.window_bounds()?;
        let x = x - bounds.origin.x.0 / scale - GUTTER_W;
        let y = y - bounds.origin.y.0 / scale - HEAD_H;
        let sheet = self.active.get_untracked();
        let col = self.widths.with_untracked(|w| {
            let mut right = 0.0;
            w[sheet]
                .iter()
                .position(|width| {
                    right += width;
                    x < right
                })
                .unwrap_or(usize::from(COLS) - 1)
        });
        let row = (y / ROW_H).floor().clamp(0.0, (ROWS - 1) as f32);
        Some(Addr::new(col as u16, row as u32))
    }

    /// A press on a cell, a column letter, a row number or the fill handle.
    pub fn press(self, what: Press, x: f32, y: f32, extend: bool) {
        let Some(at) = self.cell_at(x, y) else { return };
        self.pointer.set_value((x, y));
        // While a formula is being typed, a pressed cell goes into it and the entry goes on.
        if what == Press::Cells && self.point_at(at, extend) {
            self.press.set_value(Some(Press::Point));
            return;
        }
        self.commit();
        self.press.set_value(Some(what));
        let anchor = self.anchor.get_untracked();
        match what {
            Press::Cells | Press::Point => self.select(at, extend),
            Press::Columns if extend => self.select_columns(anchor.col, at.col),
            Press::Columns => self.select_columns(at.col, at.col),
            Press::Rows if extend => self.select_rows(anchor.row, at.row),
            Press::Rows => self.select_rows(at.row, at.row),
            Press::Fill => self.fill_to.set(Some(self.area_untracked())),
        }
        self.port.focus();
    }

    /// The pointer moved while pressed.
    pub fn drag(self, x: f32, y: f32) {
        let Some(what) = self.press.get_value() else {
            return;
        };
        self.pointer.set_value((x, y));
        let Some(at) = self.cell_at(x, y) else { return };
        let anchor = self.anchor.get_untracked();
        match what {
            Press::Cells => self.cursor.set(at),
            Press::Columns => self.select_columns(anchor.col, at.col),
            Press::Rows => self.select_rows(anchor.row, at.row),
            Press::Fill => self
                .fill_to
                .set(Some(fill_target(self.area_untracked(), at))),
            Press::Point => self.point_to(at),
        }
        self.scroll_past_edge();
    }

    pub fn release(self) {
        if self.press.get_value() == Some(Press::Fill) {
            self.finish_fill();
        }
        self.press.set_value(None);
        self.edge_scroll.set_value(None);
    }

    pub fn is_pressed(self) -> bool {
        self.press.get_value().is_some()
    }

    // ---- scrolling -------------------------------------------------------------------------

    /// Scrolls the grid as little as it takes to show `at` clear of the sticky headers.
    pub fn reveal(self, at: Addr) {
        let scale = self.port.scale();
        let position = self.port.scroll_position();
        let (sx, sy) = (position.offset.x.0 / scale, position.offset.y.0 / scale);
        let (vw, vh) = (
            position.scrollport.width.0 / scale,
            position.scrollport.height.0 / scale,
        );
        let (left, top, width, height) = self.rect(Area::spanning(at, at));
        let x = if left - GUTTER_W < sx {
            left - GUTTER_W
        } else if left + width > sx + vw {
            (left + width - vw).min(left - GUTTER_W)
        } else {
            sx
        };
        let y = if top - HEAD_H < sy {
            top - HEAD_H
        } else if top + height > sy + vh {
            top + height - vh
        } else {
            sy
        };
        if (x, y) != (sx, sy) {
            self.scroll_to(x, y);
        }
    }

    pub(super) fn scroll_to(self, x: f32, y: f32) {
        let scale = self.port.scale();
        let to = Point::new(DevicePx(x.max(0.0) * scale), DevicePx(y.max(0.0) * scale));
        self.port
            .scroll_to(ScrollTarget::Offset(to), ScrollBehavior::Instant);
    }

    // ---- sheets ----------------------------------------------------------------------------

    /// Opens another sheet where it was left: the same active cell, selection and scroll.
    pub fn open_sheet(self, index: usize) {
        let current = self.active.get_untracked();
        if index == current {
            return;
        }
        self.commit();
        let scale = self.port.scale();
        let offset = self.port.scroll_offset();
        let left = (
            self.cursor.get_untracked(),
            self.anchor.get_untracked(),
            offset.x.0 / scale,
            offset.y.0 / scale,
        );
        self.views.update_value(|views| views[current] = left);
        let (cursor, anchor, x, y) = self.views.with_value(|views| views[index]);
        self.active.set(index);
        self.cursor.set(cursor);
        self.anchor.set(anchor);
        self.scroll_to(x, y);
    }

    /// Opens the sheet `by` tabs along, stopping at the first and the last.
    pub fn open_next_sheet(self, by: isize) {
        let count = self.sheets.with_untracked(Vec::len);
        let index = self.active.get_untracked().saturating_add_signed(by);
        self.open_sheet(index.min(count - 1));
    }

    /// Adds an empty sheet after the last one and opens it.
    pub fn add_sheet(self) {
        let names = self.sheet_names();
        let name = (names.len() + 1..)
            .map(|n| format!("Sheet{n}"))
            .find(|name| !names.contains(name))
            .unwrap_or_default();
        let sheet = SheetData {
            name,
            cells: HashMap::new(),
        };
        // Every remembered state gains the sheet too, so undo never takes a tab away.
        self.history.update_value(|(past, future)| {
            for state in past.iter_mut().chain(future.iter_mut()) {
                state.push(sheet.clone());
            }
        });
        self.sheets.update(|sheets| sheets.push(sheet));
        self.widths
            .update(|widths| widths.push([DEFAULT_WIDTH; COLS as usize]));
        let home = Addr::default();
        self.views
            .update_value(|views| views.push((home, home, 0.0, 0.0)));
        self.open_sheet(names.len());
    }
}

/// The selection grown towards `at` along whichever axis the pointer has gone further out.
fn fill_target(source: Area, at: Addr) -> Area {
    let out = |a: i64, b: i64| (a - b).max(0);
    let down = out(i64::from(at.row), i64::from(source.to.row));
    let up = out(i64::from(source.from.row), i64::from(at.row));
    let right = out(i64::from(at.col), i64::from(source.to.col));
    let left = out(i64::from(source.from.col), i64::from(at.col));
    let mut target = source;
    if down.max(up) >= right.max(left) {
        if down > 0 {
            target.to.row = at.row;
        } else if up > 0 {
            target.from.row = at.row;
        }
    } else if right > 0 {
        target.to.col = at.col;
    } else {
        target.from.col = at.col;
    }
    target
}
