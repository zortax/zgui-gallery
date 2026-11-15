//! The drawn keyboard: the keys held down, the modifiers' layer, and presses on the keys.

use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::vocab::KeyEvent;

use super::chord::Stroke;
use super::keymap::{Keymap, SearchMode};
use super::layout::{self, Cap};
use super::listing::{mod_name, mods_of};

impl Keymap {
    /// Lights or puts out the key of a key event, and follows the modifiers held.
    ///
    /// The modifiers come from two places. A key going down reports every modifier held, also
    /// one pressed before the block had the focus. A key coming up is trusted only for the
    /// modifier keys seen going down, because a platform reports the modifiers of a release
    /// before or after it has let go of them depending on which key it was.
    pub fn note_key(self, event: &KeyEvent, mods: Modifiers, down: bool) {
        let Some(code) = layout::code_of(event) else {
            return;
        };
        let modifier = layout::cap(code).map_or(Modifiers::NONE, |cap| cap.modifier);
        self.pressed.update(|pressed| {
            pressed.retain(|c| *c != code);
            if down {
                pressed.push(code);
            }
        });
        let held = if down {
            mods.with(modifier, true)
        } else {
            let seen = self.pressed.with_untracked(|p| {
                p.iter()
                    .filter_map(|c| layout::cap(c))
                    .fold(Modifiers::NONE, |m, cap| m | cap.modifier)
            });
            Modifiers::from_bits_truncate(mods.bits() & seen.bits())
        };
        if self.held.get_untracked() != held {
            self.held.set(held);
        }
    }

    /// A key pressed while the drawn keyboard has the focus: the panel describes it.
    pub fn press_key(self, event: &KeyEvent) {
        if let Some(cap) = layout::code_of(event).and_then(layout::cap)
            && cap.modifier.is_empty()
        {
            self.inspected.set(Some(cap.code));
        }
    }

    /// Puts every key out whenever the keyboard leaves the block: focus moving to something
    /// outside it (or to nothing), or the window losing the keyboard to another one. The keys
    /// held then come up where the block cannot hear them, so they would stay lit.
    pub fn follow_focus(self, root: NodeRef) {
        let focused = focused_node();
        let window_focused = try_use_window().map(|window| window.focused());
        let release = RenderEffect::new(move |_| {
            let away = focused.get().is_none_or(|node| !root.contains(node));
            let blurred = window_focused.is_some_and(|focused| !focused.get());
            if away || blurred {
                self.release_keys();
            }
        });
        on_cleanup_local(move || drop(release));
    }

    fn release_keys(self) {
        if self.pressed.with_untracked(|p| !p.is_empty()) {
            self.pressed.set(Vec::new());
        }
        if !self.held.get_untracked().is_empty() {
            self.held.set(Modifiers::NONE);
        }
    }

    /// A press on a drawn key: a modifier toggles that modifier's layer, any other key searches
    /// for itself under the modifiers being shown.
    pub fn press_cap(self, cap: &'static Cap) {
        if !cap.modifier.is_empty() {
            let name = mod_name(cap.modifier).to_owned();
            self.mod_filter.update(|on| {
                if let Some(at) = on.iter().position(|n| *n == name) {
                    on.remove(at);
                } else {
                    on.push(name);
                }
            });
            return;
        }
        self.inspected.set(Some(cap.code));
        let stroke = Stroke {
            mods: self.layer_untracked(),
            key: cap.code,
        };
        self.search_keys.set(vec![stroke]);
        self.search_mode.set(SearchMode::Keys);
    }

    fn layer_untracked(self) -> Modifiers {
        match self.held.get_untracked() {
            m if m.is_empty() => mods_of(&self.mod_filter.get_untracked()),
            m => m,
        }
    }
}
