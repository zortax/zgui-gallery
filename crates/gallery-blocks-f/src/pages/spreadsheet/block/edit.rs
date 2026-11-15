//! Changing the workbook: entries, styles, the fill handle, copy and paste, undo.

use zgui::prelude::*;

use super::addr::Addr;
use super::book::{Book, Editing};
use super::fill::fill;
use super::formula::shift;
use super::model::{Align, Cell, Fill, NumberKind, Style};

/// How many steps undo remembers.
const HISTORY: usize = 100;

impl Book {
    /// Starts editing the active cell, with `text` in place of what it holds when given.
    pub fn begin_edit(self, how: Editing, text: Option<String>) {
        if self.editing.get_untracked().is_some() {
            return;
        }
        if let Some(text) = text {
            self.draft.set(text);
        }
        self.editing.set(Some(how));
    }

    /// F2 while editing: between moving the caret and finishing with the arrow keys.
    pub fn toggle_edit_mode(self) {
        self.editing.update(|editing| {
            *editing = match *editing {
                Some(Editing::Enter) => Some(Editing::Edit),
                Some(Editing::Edit) => Some(Editing::Enter),
                other => other,
            }
        });
    }

    /// Writes the draft into the active cell. Nothing happens when nothing is being edited.
    pub fn commit(self) {
        if self.editing.get_untracked().is_none() {
            return;
        }
        let at = self.cursor.get_untracked();
        let text = self.draft.get_untracked();
        self.editing.set(None);
        self.pointing.set(None);
        let sheet = self.active.get_untracked();
        if self.sheets.with_untracked(|s| s[sheet].input(at) != text) {
            self.change(|sheet| {
                let style = sheet.style(at);
                let style = match (style.kind, text.trim_end().ends_with('%')) {
                    // Typing `8%` into a plain cell makes it a percentage, as it reads.
                    (NumberKind::General, true) => style.format(NumberKind::Percent, 1),
                    _ => style,
                };
                sheet.put(at, Cell { input: text, style });
            });
        }
    }

    /// Leaves the cell as it was.
    pub fn cancel(self) {
        self.editing.set(None);
        self.pointing.set(None);
    }

    /// Delete: empties the selected cells and keeps their styles.
    pub fn clear(self) {
        let area = self.area_untracked();
        self.change(|sheet| {
            let cells: Vec<Addr> = sheet
                .cells
                .keys()
                .copied()
                .filter(|at| area.contains(*at))
                .collect();
            for at in cells {
                let style = sheet.style(at);
                sheet.put(
                    at,
                    Cell {
                        input: String::new(),
                        style,
                    },
                );
            }
        });
    }

    // ---- styles ----------------------------------------------------------------------------

    /// Changes the style of every selected cell.
    fn restyle(self, change: impl Fn(&mut Style)) {
        let area = self.area_untracked();
        self.change(|sheet| {
            for at in area.cells() {
                let mut cell = sheet.cells.get(&at).cloned().unwrap_or_default();
                change(&mut cell.style);
                sheet.put(at, cell);
            }
        });
    }

    /// The selection becomes bold unless the active cell already is.
    pub fn toggle_bold(self) {
        let bold = !self.active_style_untracked().bold;
        self.restyle(|style| style.bold = bold);
    }

    pub fn toggle_italic(self) {
        let italic = !self.active_style_untracked().italic;
        self.restyle(|style| style.italic = italic);
    }

    pub fn set_align(self, align: Align) {
        self.restyle(|style| style.align = align);
    }

    pub fn set_fill(self, fill: Fill) {
        self.restyle(|style| style.fill = fill);
    }

    pub fn set_kind(self, kind: NumberKind) {
        self.restyle(|style| {
            style.kind = kind;
            style.decimals = kind.default_decimals();
        });
    }

    /// One decimal place more or fewer. A cell in General becomes a Number to show them.
    pub fn bump_decimals(self, by: i8) {
        self.restyle(|style| {
            if style.kind == NumberKind::General {
                style.kind = NumberKind::Number;
            }
            style.decimals = style.decimals.saturating_add_signed(by).min(6);
        });
    }

    fn active_style_untracked(self) -> Style {
        let at = self.cursor.get_untracked();
        let sheet = self.active.get_untracked();
        self.sheets.with_untracked(|s| s[sheet].style(at))
    }

    pub fn set_width(self, col: u16, width: f32) {
        let sheet = self.active.get_untracked();
        self.widths
            .update(|w| w[sheet][usize::from(col)] = width.round());
    }

    // ---- fill, copy, paste -----------------------------------------------------------------

    /// The fill handle was let go: the selection's pattern runs on over the dragged cells.
    pub(super) fn finish_fill(self) {
        let Some(target) = self.fill_to.get_untracked() else {
            return;
        };
        self.fill_to.set(None);
        let source = self.area_untracked();
        if target == source {
            return;
        }
        self.change(|sheet| {
            for (at, cell) in fill(sheet, source, target) {
                sheet.put(at, cell);
            }
        });
        self.anchor.set(target.from);
        self.cursor.set(target.to);
    }

    pub fn copy(self) {
        self.clip
            .set_value(Some((self.active.get_untracked(), self.area_untracked())));
    }

    /// Pastes what was copied with its top-left corner at the active cell. Formulas move their
    /// relative references by as far as they moved.
    pub fn paste(self) {
        let Some((from_sheet, source)) = self.clip.get_value() else {
            return;
        };
        let to = self.cursor.get_untracked();
        let (dc, dr) = (
            i32::from(to.col) - i32::from(source.from.col),
            to.row as i32 - source.from.row as i32,
        );
        let cells: Vec<(Addr, Cell)> = self.sheets.with_untracked(|sheets| {
            source
                .cells()
                .map(|at| {
                    let mut cell = sheets[from_sheet]
                        .cells
                        .get(&at)
                        .cloned()
                        .unwrap_or_default();
                    if cell.input.starts_with('=') {
                        cell.input = shift(&cell.input, dc, dr);
                    }
                    (at.step(dc, dr), cell)
                })
                .collect()
        });
        self.change(|sheet| {
            for (at, cell) in cells {
                sheet.put(at, cell);
            }
        });
        self.anchor.set(to);
        self.cursor.set(source.to.step(dc, dr));
    }

    // ---- undo ------------------------------------------------------------------------------

    /// Every change to the sheet goes through here, so that undo can take it back.
    fn change(self, edit: impl FnOnce(&mut super::model::SheetData)) {
        let before = self.sheets.get_untracked();
        let sheet = self.active.get_untracked();
        self.sheets.update(|sheets| edit(&mut sheets[sheet]));
        if self.sheets.with_untracked(|now| *now == before) {
            return;
        }
        self.history.update_value(|(past, future)| {
            past.push(before);
            if past.len() > HISTORY {
                past.remove(0);
            }
            future.clear();
        });
        self.count_history();
    }

    pub fn undo(self) {
        self.step_history(true);
    }

    pub fn redo(self) {
        self.step_history(false);
    }

    fn step_history(self, back: bool) {
        self.commit();
        let now = self.sheets.get_untracked();
        let mut restored = None;
        self.history.update_value(|(past, future)| {
            let (from, to) = if back { (past, future) } else { (future, past) };
            restored = from.pop();
            if restored.is_some() {
                to.push(now);
            }
        });
        if let Some(state) = restored {
            self.sheets.set(state);
            self.count_history();
        }
    }

    fn count_history(self) {
        let depth = self
            .history
            .with_value(|(past, future)| (past.len(), future.len()));
        self.depth.set(depth);
    }
}
