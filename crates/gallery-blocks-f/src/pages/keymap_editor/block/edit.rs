//! Changing keybindings: recording one, saving it over others, removing, resetting and undoing.

use std::time::Duration;

use zgui::prelude::*;

use super::chord::{Chord, Stroke};
use super::keymap::{Keymap, SearchMode};
use super::model::{Notice, Row, Source};

/// How long a note such as "Copied …" stays on the line under the table.
const NOTE_FOR: Duration = Duration::from_secs(4);
/// How many steps Undo remembers.
const HISTORY: usize = 100;

impl Keymap {
    /// Opens the recorder in a row's keybinding cell.
    pub fn begin_edit(self, id: u32) {
        if self.row_untracked(id).is_none() {
            return;
        }
        self.cursor.set(Some(id));
        self.draft.set(Vec::new());
        self.editing.set(Some(id));
        self.notice.set(Notice::Idle);
    }

    /// Takes a stroke into the keybinding being recorded. A second stroke makes a two-stroke
    /// keybinding (Ctrl+K Ctrl+S); a third starts again.
    pub fn record(self, stroke: Stroke) {
        self.draft.update(|draft| {
            if draft.len() >= 2 {
                draft.clear();
            }
            draft.push(stroke);
        });
    }

    /// Closes the recorder and leaves the row as it was. The table takes the focus back.
    pub fn cancel_edit(self) {
        if self.editing.get_untracked().is_none() {
            return;
        }
        self.editing.set(None);
        self.draft.set(Vec::new());
        self.port.focus();
    }

    /// Gives the row what was recorded. When other rows already use it, the line under the
    /// table says so and offers to take it from them.
    pub fn save_edit(self) {
        let Some(id) = self.editing.get_untracked() else {
            return;
        };
        let Some(chord) = self.draft.with_untracked(|d| Chord::from_strokes(d)) else {
            self.cancel_edit();
            return;
        };
        self.editing.set(None);
        self.draft.set(Vec::new());
        if self
            .row_untracked(id)
            .is_some_and(|r| r.chord != Some(chord))
        {
            self.change(|rows| assign(rows, id, Some(chord)));
        }
        let others = self.clashes(id, chord);
        if others.is_empty() {
            self.note(format!("“{}” is now {}", self.title(id), chord.text()));
        } else {
            self.notice_timer.set_value(None);
            self.notice.set(Notice::Conflict {
                row: id,
                chord,
                others,
            });
        }
        self.port.focus();
    }

    pub fn remove(self, id: u32) {
        if self.row_untracked(id).is_none_or(|r| r.chord.is_none()) {
            return;
        }
        self.change(|rows| assign(rows, id, None));
        self.note(format!("Removed the keybinding of “{}”", self.title(id)));
    }

    /// Puts back what the application ships.
    pub fn reset(self, id: u32) {
        let Some(row) = self.row_untracked(id).filter(|r| r.source == Source::User) else {
            return;
        };
        self.change(|rows| {
            if let Some(it) = rows.iter_mut().find(|r| r.id == id) {
                it.when = it.default_when;
            }
            assign(rows, id, row.default);
        });
        let to = row
            .default
            .map_or_else(|| "no keybinding".to_owned(), Chord::text);
        self.note(format!("Reset “{}” to {to}", self.title(id)));
    }

    pub fn reset_all(self) {
        let changed = self.user_rows();
        if changed == 0 {
            return;
        }
        self.change(|rows| {
            for row in rows.iter_mut().filter(|r| r.source == Source::User) {
                row.chord = row.default;
                row.when = row.default_when;
                row.source = Source::Default;
            }
        });
        self.note(format!("Reset {changed} keybindings"));
    }

    pub fn user_rows(self) -> usize {
        self.rows
            .with(|rows| rows.iter().filter(|r| r.source == Source::User).count())
    }

    pub fn undo(self) {
        let mut previous = None;
        self.history.update_value(|h| previous = h.pop());
        let Some(previous) = previous else {
            return;
        };
        self.rows.set(previous);
        self.depth.set(self.history.with_value(Vec::len));
        self.note("Undone".to_owned());
    }

    /// Puts the command's identifier on the clipboard.
    pub fn copy_id(self, id: u32) {
        let Some(row) = self.row_untracked(id) else {
            return;
        };
        let command = Keymap::command(&row).id;
        if let Some(clipboard) = self.clipboard.get_value() {
            clipboard.set_text(ClipboardKind::Standard, command);
        }
        self.note(format!("Copied {command}"));
    }

    /// Searches for the row's keybinding, which lists every command that shares it.
    pub fn show_same(self, id: u32) {
        let Some(chord) = self.row_untracked(id).and_then(|r| r.chord) else {
            return;
        };
        self.mod_filter.set(Vec::new());
        self.user_only.set(false);
        self.search_keys.set(chord.strokes().collect());
        self.search_mode.set(SearchMode::Keys);
        self.reveal(id);
    }

    /// Changes the rows as one step Undo can take back.
    pub(super) fn change(self, edit: impl FnOnce(&mut Vec<Row>)) {
        let before = self.rows.get_untracked();
        self.history.update_value(|h| {
            h.push(before);
            if h.len() > HISTORY {
                h.remove(0);
            }
        });
        self.rows.update(edit);
        self.depth.set(self.history.with_value(Vec::len));
    }

    /// Shows a note on the line under the table for a few seconds.
    pub(super) fn note(self, text: String) {
        self.notice.set(Notice::Done(text.clone()));
        let notice = self.notice;
        let handle = self.timers.with_value(|timers| {
            timers.as_ref().map(|t| {
                t.set_timeout(NOTE_FOR, move || {
                    if notice.with_untracked(|n| *n == Notice::Done(text)) {
                        notice.set(Notice::Idle);
                    }
                })
            })
        });
        self.notice_timer.set_value(handle);
    }

    pub(super) fn title(self, id: u32) -> &'static str {
        self.row_untracked(id)
            .map_or("", |r| Keymap::command(&r).title)
    }
}

/// Gives a row a keybinding. A row that ends up with what the application ships, in the
/// context it ships it for, is the application's again; anything else is the person's.
pub(super) fn assign(rows: &mut [Row], id: u32, chord: Option<Chord>) {
    if let Some(row) = rows.iter_mut().find(|r| r.id == id) {
        row.chord = chord;
        row.source = if chord == row.default && row.when == row.default_when {
            Source::Default
        } else {
            Source::User
        };
    }
}
