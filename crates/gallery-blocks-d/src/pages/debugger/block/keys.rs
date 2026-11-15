use zgui::prelude::*;

use super::run::Step;
use super::session::Session;

/// The debugger's keys, as VS Code has them. Returns whether the key was one of them.
pub fn debug_key(session: Session, key: &Key, modifiers: Modifiers) -> bool {
    let (ctrl, shift) = (modifiers.control(), modifiers.shift());
    match key {
        Key::Named(NamedKey::F5) if ctrl && shift => session.restart(),
        Key::Named(NamedKey::F5) if shift => session.terminate(),
        Key::Named(NamedKey::F5) => session.resume(),
        Key::Named(NamedKey::F6) => session.pause(),
        Key::Named(NamedKey::F9) => session.toggle_at_caret(),
        Key::Named(NamedKey::F10) => session.step(Step::Over),
        Key::Named(NamedKey::F11) if shift => session.step(Step::Out),
        Key::Named(NamedKey::F11) => session.step(Step::Into),
        _ => return false,
    }
    true
}

impl Session {
    /// F9: a breakpoint on the caret's line of the file in the editor, or none.
    pub fn toggle_at_caret(self) {
        let file = self.shown.get_untracked();
        if let Some(editor) = self.editor_untracked(file) {
            let line = editor.cursor_position().get_untracked().line;
            self.breakpoints.toggle(file, line);
        }
    }
}
