use zgui::prelude::*;

use super::data::ORIGINAL;
use super::doc::HexDoc;

/// One overwritten byte, for undo and redo.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct Edit {
    offset: usize,
    before: u8,
    after: u8,
}

/// Overwriting bytes, and taking it back.
impl HexDoc {
    pub fn modified_count(self) -> usize {
        self.bytes.with(|b| {
            b.iter()
                .zip(ORIGINAL.iter())
                .filter(|(a, o)| a != o)
                .count()
        })
    }

    pub fn can_undo(self) -> bool {
        self.undo.with(|u| !u.is_empty())
    }

    pub fn can_redo(self) -> bool {
        self.redo.with(|r| !r.is_empty())
    }

    /// Types one hex digit over the caret's nibble, then moves on: to the low nibble, or to the
    /// next byte. Both nibbles of a byte are one step of undo.
    pub fn type_nibble(self, digit: u8) {
        if self.read_only.get_untracked() {
            return;
        }
        let offset = self.cursor.get_untracked();
        let low = self.nibble.get_untracked() == 1;
        let before = self.bytes.with_untracked(|b| b[offset]);
        let after = if low {
            (before & 0xF0) | digit
        } else {
            (digit << 4) | (before & 0x0F)
        };
        self.bytes.update(|b| b[offset] = after);
        self.redo.update(Vec::clear);
        self.undo.update(|undo| match undo.last_mut() {
            Some(last) if low && last.offset == offset => last.after = after,
            _ => undo.push(Edit {
                offset,
                before,
                after,
            }),
        });
        if low {
            self.step(1, false);
        } else {
            self.anchor.set(offset);
            self.nibble.set(1);
        }
    }

    /// Types one character over the caret's byte, from the text column.
    pub fn type_char(self, byte: u8) {
        if self.read_only.get_untracked() {
            return;
        }
        let offset = self.cursor.get_untracked();
        let before = self.bytes.with_untracked(|b| b[offset]);
        self.bytes.update(|b| b[offset] = byte);
        self.redo.update(Vec::clear);
        self.undo.update(|undo| {
            undo.push(Edit {
                offset,
                before,
                after: byte,
            });
        });
        self.step(1, false);
    }

    pub fn undo(self) {
        let Some(edit) = self.undo.try_update(Vec::pop).flatten() else {
            return;
        };
        self.bytes.update(|b| b[edit.offset] = edit.before);
        self.redo.update(|r| r.push(edit));
        self.place(edit.offset, false);
        self.reveal(false);
    }

    pub fn redo(self) {
        let Some(edit) = self.redo.try_update(Vec::pop).flatten() else {
            return;
        };
        self.bytes.update(|b| b[edit.offset] = edit.after);
        self.undo.update(|u| u.push(edit));
        self.place(edit.offset, false);
        self.reveal(false);
    }
}
