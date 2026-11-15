use zgui::prelude::*;

use super::data::{AUTO_LOCK, MASTER_PASSWORD};
use super::vault::Vault;

/// Locking and unlocking, by hand or after a while without input.
impl Vault {
    /// Locks the vault. Everything shown in clear is masked again, an unsaved edit is dropped,
    /// an open popover or menu closes, and a secret still on the clipboard is cleared.
    pub fn lock(self) {
        if self.locked.get_untracked() {
            return;
        }
        self.cancel_edit();
        self.surface.set(None);
        self.revealed.set(Vec::new());
        self.clear_pending_clipboard();
        self.master.set(String::new());
        self.unlock_error.set(None);
        self.locked.set(true);
    }

    /// Checks the master password. A wrong one keeps the vault locked and says so in the line
    /// reserved for it.
    pub fn unlock(self) {
        if self.master.with_untracked(|m| m == MASTER_PASSWORD) {
            self.locked.set(false);
            self.master.set(String::new());
            self.unlock_error.set(None);
            self.attempts.set(0);
            self.touch();
            return;
        }
        let attempts = self.attempts.get_untracked() + 1;
        self.attempts.set(attempts);
        let message = if self.master.with_untracked(String::is_empty) {
            "Enter your master password.".to_owned()
        } else if attempts >= 3 {
            format!("Incorrect master password ({attempts} attempts). Check Caps Lock.")
        } else {
            "Incorrect master password. Try again.".to_owned()
        };
        self.unlock_error.set(Some(message));
    }

    /// Typing into the master password field clears an old error.
    pub fn type_master(self, text: String) {
        self.master.set(text);
        if self.unlock_error.with_untracked(Option::is_some) {
            self.unlock_error.set(None);
        }
    }

    /// Input happened: the auto-lock countdown starts again.
    pub fn touch(self) {
        if self.idle_left.get_untracked() != AUTO_LOCK {
            self.idle_left.set(AUTO_LOCK);
        }
    }

    /// A key pressed in the generator or the menu. Those are portalled out of the block, so its
    /// own listeners never hear them: the key counts as input, and Ctrl+L locks from there too.
    pub fn surface_key(self, ev: &mut EventCx<'_, events::KeyDown>) {
        self.touch();
        let lock = ev.modifiers.control()
            && ev
                .key
                .as_str()
                .is_some_and(|key| key.eq_ignore_ascii_case("l"));
        if lock {
            self.lock();
            ev.prevent_default();
            ev.stop_propagation();
        }
    }

    pub(super) fn tick_idle(self) {
        if self.locked.get_untracked() {
            return;
        }
        let left = self.idle_left.get_untracked().saturating_sub(1);
        self.idle_left.set(left);
        if left == 0 {
            self.lock();
        }
    }
}
