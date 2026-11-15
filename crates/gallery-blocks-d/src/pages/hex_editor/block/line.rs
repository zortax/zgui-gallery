use zgui::prelude::*;

use super::data::{ORIGINAL, ROW_BYTES};
use super::doc::{HexDoc, Side};

/// What one grid row needs to know, narrowed to that row.
///
/// Each field is a memo over the document's signals. A memo wakes its readers only when its own
/// answer changes, so moving the caret within one row restyles that row's cells and no others,
/// and an edit restyles the row it was made in.
#[derive(Copy, Clone)]
pub struct Line {
    pub doc: HexDoc,
    pub base: usize,
    /// The row's bytes as they are now.
    pub values: Memo<[u8; ROW_BYTES]>,
    /// The selected columns, inclusive.
    pub selected: Memo<Option<(usize, usize)>>,
    /// The caret's column, when the caret is in this row.
    pub caret: Memo<Option<usize>>,
    /// One bit per column: changed from the file on disk.
    pub modified: Memo<u16>,
    /// One bit per column: part of a find match.
    pub found: Memo<u16>,
}

impl Line {
    pub fn new(doc: HexDoc, row: usize) -> Self {
        let base = row * ROW_BYTES;
        let end = (base + ROW_BYTES).min(doc.len());
        let values = Memo::new(move |_| {
            let mut out = [0; ROW_BYTES];
            doc.bytes
                .with(|b| out[..end - base].copy_from_slice(&b[base..end]));
            out
        });
        let selected = Memo::new(move |_| {
            let (lo, hi) = doc.selection();
            (hi >= base && lo < end).then(|| (lo.max(base) - base, hi.min(end - 1) - base))
        });
        let caret = Memo::new(move |_| {
            let at = doc.cursor.get();
            (at >= base && at < end).then_some(at - base)
        });
        let modified = Memo::new(move |_| {
            let now = values.get();
            (0..end - base)
                .filter(|col| now[*col] != ORIGINAL[base + col])
                .fold(0_u16, |bits, col| bits | 1 << col)
        });
        let found = Memo::new(move |_| {
            let width = doc
                .query
                .with(|q| super::decode::pattern(q).map_or(0, |p| p.0.len()));
            doc.matches.with(|starts| {
                // Only matches that start at most `width - 1` bytes before the row can reach it.
                let first = starts.partition_point(|s| s + width <= base);
                starts[first..]
                    .iter()
                    .take_while(|s| **s < end)
                    .fold(0_u16, |mut bits, s| {
                        for at in (*s).max(base)..(*s + width).min(end) {
                            bits |= 1 << (at - base);
                        }
                        bits
                    })
            })
        });
        Self {
            doc,
            base,
            values,
            selected,
            caret,
            modified,
            found,
        }
    }

    /// How the selection meets a cell: `one`, `start`, `mid` or `end`, for rounding its ends.
    pub fn selection_at(self, col: usize) -> Option<String> {
        let (a, b) = self.selected.get()?;
        let shape = match (col == a, col == b) {
            _ if col < a || col > b => return None,
            (true, true) => "one",
            (true, false) => "start",
            (false, true) => "end",
            (false, false) => "mid",
        };
        Some(shape.to_owned())
    }

    /// The caret as a cell shows it: `active` on the side that types, `ghost` on the other.
    pub fn caret_at(self, col: usize, side: Side) -> Option<String> {
        (self.caret.get() == Some(col)).then(|| {
            if self.doc.side.get() == side {
                "active".to_owned()
            } else {
                "ghost".to_owned()
            }
        })
    }

    pub fn flag(bits: Memo<u16>, col: usize) -> Option<String> {
        (bits.get() & (1 << col) != 0).then(|| "true".to_owned())
    }

    /// Presses a cell: moves the caret there, or extends to it with Shift, and starts a drag.
    pub fn press(self, col: usize, side: Side, shift: bool) {
        let doc = self.doc;
        if doc.side.get_untracked() != side {
            doc.side.set(side);
        }
        doc.place(self.base + col, shift);
        doc.dragging.set(true);
    }

    /// The pointer entered a cell; while a drag is on, the selection follows it.
    pub fn drag_over(self, col: usize) {
        if self.doc.dragging.get_untracked() {
            self.doc.place(self.base + col, true);
        }
    }
}
