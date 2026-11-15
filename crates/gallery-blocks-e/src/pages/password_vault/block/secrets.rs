use zgui::prelude::*;

use super::data::CLIPBOARD_CLEAR;
use super::vault::{Copied, Vault};

/// Revealing secrets and copying them.
impl Vault {
    pub fn is_revealed(self, field: usize) -> bool {
        self.revealed.with(|r| r.contains(&field))
    }

    /// Shows a secret field of the selected item in clear, or masks it again.
    pub fn toggle_revealed(self, field: usize) {
        self.revealed
            .update(|r| match r.iter().position(|f| *f == field) {
                Some(at) => {
                    r.remove(at);
                }
                None => r.push(field),
            });
    }

    /// Puts a secret on the clipboard and starts the countdown that takes it off again.
    pub fn copy(self, what: Copied, text: String) {
        self.clipboard
            .with_value(|clipboard| clipboard.set_text(ClipboardKind::Standard, text.clone()));
        self.clip_value.set_value(text);
        self.copied.set(Some(what));
        self.clip_left.set(CLIPBOARD_CLEAR);
        self.clip_count.update(|n| *n += 1);
    }

    pub fn is_copied(self, what: Copied) -> bool {
        self.copied.get() == Some(what)
    }

    pub(super) fn tick_clipboard(self) {
        let left = self.clip_left.get_untracked();
        if left == 0 {
            return;
        }
        self.clip_left.set(left - 1);
        if left == 1 {
            self.clear_clipboard();
        }
    }

    /// Clears a secret of ours that is still waiting out its countdown, now.
    pub fn clear_pending_clipboard(self) {
        if self.clip_left.get_untracked() > 0 {
            self.clear_clipboard();
        }
    }

    /// Empties the clipboard, but only if it still holds what we put there: something the
    /// user copied from elsewhere in the meantime is theirs.
    pub fn clear_clipboard(self) {
        let ours = self.clip_value.get_value();
        self.clipboard.with_value(|clipboard| {
            let clipboard = clipboard.clone();
            clipboard
                .clone()
                .read_text(ClipboardKind::Standard, move |now| {
                    if now.as_deref() == Some(ours.as_str()) {
                        clipboard.clear(ClipboardKind::Standard);
                    }
                });
        });
        self.clip_value.set_value(String::new());
        self.copied.set(None);
        self.clip_left.set(0);
    }
}
