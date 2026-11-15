use std::rc::Rc;

use zgui::prelude::*;

use super::answer::{OutColumn, ResultSet};
use super::catalog::Key;
use super::execute::order;
use super::value::Value;

/// The height of one body row, in CSS pixels; the window of built rows is decided from it.
pub const ROW: f32 = 26.0;
/// The height of the header row.
pub const HEAD: f32 = 32.0;
/// The width of the row-number column.
pub const NUMBERS: f32 = 56.0;

/// A cell, by its position in the sorted rows and its column.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Cell {
    pub row: usize,
    pub col: usize,
}

/// A rectangle of cells, from where the selection started to where it reaches now.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Cells {
    pub anchor: Cell,
    pub head: Cell,
}

impl Cells {
    pub fn rows(self) -> std::ops::RangeInclusive<usize> {
        self.anchor.row.min(self.head.row)..=self.anchor.row.max(self.head.row)
    }

    pub fn cols(self) -> std::ops::RangeInclusive<usize> {
        self.anchor.col.min(self.head.col)..=self.anchor.col.max(self.head.col)
    }

    pub fn contains(self, cell: Cell) -> bool {
        self.rows().contains(&cell.row) && self.cols().contains(&cell.col)
    }
}

/// The result grid: the rows of the last result, the order the user sorted them in, the
/// column widths and the selected cells. Sorting reorders positions only; the rows stay put.
#[derive(Copy, Clone)]
pub struct Grid {
    pub data: RwSignal<Option<Rc<ResultSet>>, LocalStorage>,
    /// Row indices into `data`, in display order.
    pub order: RwSignal<Rc<Vec<u32>>, LocalStorage>,
    /// The sorted column and whether it is descending.
    pub sort: RwSignal<Option<(usize, bool)>, LocalStorage>,
    pub widths: RwSignal<Vec<f32>, LocalStorage>,
    pub cells: RwSignal<Option<Cells>, LocalStorage>,
    /// The scroll container, which also holds the keyboard.
    pub port: NodeRef,
}

impl Grid {
    pub fn new() -> Self {
        Self {
            data: RwSignal::new_local(None),
            order: RwSignal::new_local(Rc::new(Vec::new())),
            sort: RwSignal::new_local(None),
            widths: RwSignal::new_local(Vec::new()),
            cells: RwSignal::new_local(None),
            port: NodeRef::new(),
        }
    }

    /// Shows a new result: server order, opening widths, nothing selected.
    pub fn load(self, set: ResultSet) {
        let widths = set.columns.iter().map(|c| opening_width(c)).collect();
        self.order
            .set(Rc::new((0..set.rows.len() as u32).collect()));
        self.sort.set(None);
        self.widths.set(widths);
        self.cells.set(None);
        self.data.set(Some(Rc::new(set)));
    }

    /// The value at a display position.
    pub fn value(self, row: usize, col: usize) -> Option<Value> {
        let id = self.order.with_untracked(|o| o.get(row).copied())?;
        self.data
            .with_untracked(|d| d.as_ref()?.rows.get(id as usize)?.get(col).cloned())
    }

    /// A header press: ascending, then descending, then the server's order again.
    ///
    /// The selected cell goes with its row to wherever the row lands, and stays in view. A
    /// rectangle shrinks to that cell, since its rows are no longer next to each other.
    pub fn sort_by(self, col: usize) {
        let next = match self.sort.get_untracked() {
            Some((c, false)) if c == col => Some((col, true)),
            Some((c, true)) if c == col => None,
            _ => Some((col, false)),
        };
        let Some(set) = self.data.get_untracked() else {
            return;
        };
        let head = self.cells.get_untracked().map(|c| c.head);
        let held = head.and_then(|h| self.order.with_untracked(|o| o.get(h.row).copied()));
        let mut ids: Vec<u32> = (0..set.rows.len() as u32).collect();
        if let Some((c, desc)) = next {
            ids.sort_by(|&a, &b| order(&set.rows[a as usize][c], &set.rows[b as usize][c], desc));
        }
        let moved = head.zip(held).map(|(head, id)| Cell {
            row: ids.iter().position(|&i| i == id).unwrap_or(head.row),
            col: head.col,
        });
        self.sort.set(next);
        self.order.set(Rc::new(ids));
        if let Some(cell) = moved {
            self.cells.set(Some(Cells {
                anchor: cell,
                head: cell,
            }));
            self.reveal(cell);
        }
    }

    /// The grid's track list: the row numbers, then every column at its width.
    pub fn tracks(self) -> String {
        let mut out = format!("{NUMBERS}px");
        self.widths.with(|w| {
            for width in w {
                out.push_str(&format!(" {width}px"));
            }
        });
        out
    }

    pub fn resize(self, col: usize, width: f32) {
        self.widths.update(|w| {
            if let Some(slot) = w.get_mut(col) {
                *slot = width.round();
            }
        });
    }
}

/// A column opens wide enough for its values and for its header — key icon, name, type and
/// sort arrow — and for an email or a path a little wider.
fn opening_width(column: &OutColumn) -> f32 {
    let label = column.name.chars().count() + column.ty.name().chars().count();
    let key = if column.key == Key::None { 0.0 } else { 18.0 };
    let header = 44.0 + key + label as f32 * 6.6;
    let wide = matches!(
        column.name.as_str(),
        "email" | "full_name" | "path" | "referrer" | "browser"
    );
    column.ty.width().max(header) + if wide { 64.0 } else { 0.0 }
}
