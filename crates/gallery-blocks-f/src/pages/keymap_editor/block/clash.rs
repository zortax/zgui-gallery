//! Keybindings that fight: finding them, saying so, and settling it.

use zgui::prelude::*;

use super::chord::Chord;
use super::edit::assign;
use super::keymap::Keymap;
use super::model::Notice;

impl Keymap {
    /// The other rows `chord` would fight with: the same keybinding first, then a two-stroke one
    /// it begins, or a single stroke that begins it.
    pub fn clashes(self, id: u32, chord: Chord) -> Vec<u32> {
        let mut found: Vec<(bool, u32)> = self.rows.with_untracked(|rows| {
            rows.iter()
                .filter(|r| r.id != id)
                .filter(|r| {
                    r.chord.is_some_and(|other| {
                        other == chord
                            || (chord.second.is_none()
                                && other.second.is_some()
                                && other.first == chord.first)
                            || (chord.second.is_some()
                                && other.second.is_none()
                                && other.first == chord.first)
                    })
                })
                .map(|r| (r.chord != Some(chord), r.id))
                .collect()
        });
        found.sort_unstable();
        found.into_iter().map(|(_, id)| id).collect()
    }

    /// One sentence about what `chord` clashes with, for the line under the table.
    pub fn describe_clash(self, chord: Chord, others: &[u32]) -> String {
        let Some(first) = others.first().and_then(|id| self.row_untracked(*id)) else {
            return String::new();
        };
        let title = Keymap::command(&first).title;
        let other = first.chord.expect("a clash has a keybinding");
        let head = if other == chord {
            format!("{} is also bound to “{title}”", chord.text())
        } else if chord.second.is_none() {
            format!("{} also begins “{title}” ({})", chord.text(), other.text())
        } else {
            format!("{} alone is bound to “{title}”", other.text())
        };
        match others.len() {
            1 => head,
            n => format!("{head} and {} more", n - 1),
        }
    }

    /// What the line under the table says while a keybinding is being recorded.
    pub fn recording_note(self) -> (String, bool) {
        let Some(id) = self.editing.get() else {
            return (String::new(), false);
        };
        let draft = self.draft.get();
        let Some(chord) = Chord::from_strokes(&draft) else {
            return (
                "Press the new keybinding: one combination, or two in turn. Escape cancels."
                    .to_owned(),
                false,
            );
        };
        let others = self.clashes(id, chord);
        if others.is_empty() {
            (
                format!("{} is free. Enter saves it, Escape cancels.", chord.text()),
                false,
            )
        } else {
            (
                format!(
                    "{}. Enter saves it anyway.",
                    self.describe_clash(chord, &others)
                ),
                true,
            )
        }
    }

    /// Takes the keybinding just saved away from the rows it clashed with.
    pub fn replace(self) {
        let Notice::Conflict { chord, others, .. } = self.notice.get_untracked() else {
            return;
        };
        self.change(|rows| {
            for id in &others {
                assign(rows, *id, None);
            }
        });
        let whom = match others.as_slice() {
            [one] => format!("“{}”", self.title(*one)),
            many => format!("{} commands", many.len()),
        };
        self.note(format!("Removed {} from {whom}", chord.text()));
    }

    /// Leaves both keybindings; the one whose context applies wins.
    pub fn keep_both(self) {
        self.note("Kept both keybindings".to_owned());
    }
}
