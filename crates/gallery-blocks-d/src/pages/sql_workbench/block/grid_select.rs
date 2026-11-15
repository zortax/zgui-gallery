use zgui::geom::{DevicePx, Point};
use zgui::prelude::*;

use super::grid::{Cell, Cells, Grid, HEAD, NUMBERS, ROW};

/// The selection: a press, Shift to stretch it, the keys that move it, and keeping its moving
/// end in view.
impl Grid {
    /// Whether a cell is the moving end of the selection, or inside it. Tracked.
    pub fn cell_state(self, cell: Cell) -> Option<String> {
        let cells = self.cells.get()?;
        if cells.head == cell {
            Some("head".into())
        } else if cells.contains(cell) {
            Some("in".into())
        } else {
            None
        }
    }

    /// A press on a cell: selects it, or with Shift stretches the selection to it.
    pub fn press(self, cell: Cell, extend: bool) {
        let anchor = match self.cells.get_untracked() {
            Some(cells) if extend => cells.anchor,
            _ => cell,
        };
        self.cells.set(Some(Cells { anchor, head: cell }));
    }

    /// Moves the head by rows and columns, stretching the selection with Shift.
    pub fn move_by(self, rows: isize, cols: isize, extend: bool) {
        let (len, width) = (
            self.order.with_untracked(|o| o.len()),
            self.widths.with_untracked(Vec::len),
        );
        if len == 0 || width == 0 {
            return;
        }
        let from = self
            .cells
            .get_untracked()
            .map_or(Cell { row: 0, col: 0 }, |c| c.head);
        let head = Cell {
            row: from.row.saturating_add_signed(rows).min(len - 1),
            col: from.col.saturating_add_signed(cols).min(width - 1),
        };
        self.press(head, extend);
        self.reveal(head);
    }

    pub fn select_all(self) {
        let (len, width) = (
            self.order.with_untracked(|o| o.len()),
            self.widths.with_untracked(Vec::len),
        );
        if len > 0 && width > 0 {
            let head = Cell {
                row: len - 1,
                col: width - 1,
            };
            self.cells.set(Some(Cells {
                anchor: Cell { row: 0, col: 0 },
                head,
            }));
        }
    }

    /// How many rows the scrollport shows.
    pub fn page_rows(self) -> usize {
        let scale = self.port.scale().max(0.01);
        let port = self.port.scroll_position().scrollport.height.0 / scale;
        (((port - HEAD) / ROW).floor() as usize).max(1)
    }

    /// Scrolls so the cell is clear of the sticky header and the sticky row numbers.
    pub fn reveal(self, cell: Cell) {
        let scale = self.port.scale().max(0.01);
        let position = self.port.scroll_position();
        let (x, y) = (position.offset.x.0 / scale, position.offset.y.0 / scale);
        let (w, h) = (
            position.scrollport.width.0 / scale,
            position.scrollport.height.0 / scale,
        );
        let top = cell.row as f32 * ROW;
        let to_y = if top < y {
            top
        } else if HEAD + top + ROW > y + h {
            HEAD + top + ROW - h
        } else {
            y
        };
        let (left, width) = self
            .widths
            .with_untracked(|ws| (ws[..cell.col].iter().sum::<f32>(), ws[cell.col]));
        let to_x = if left < x {
            left
        } else if NUMBERS + left + width > x + w {
            (NUMBERS + left + width - w).min(left)
        } else {
            x
        };
        if (to_x, to_y) != (x, y) {
            let to = Point::new(DevicePx(to_x * scale), DevicePx(to_y * scale));
            self.port
                .scroll_to(ScrollTarget::Offset(to), ScrollBehavior::Instant);
        }
    }
}
