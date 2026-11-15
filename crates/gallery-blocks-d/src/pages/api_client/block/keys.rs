use zgui::prelude::*;

use super::workspace::Workspace;

/// The client's keys: Ctrl+Enter sends the request of the tab showing, Ctrl+S saves it.
/// Returns whether the key was one of them. The editors hear these first, through their key
/// filters, and every other control lets them bubble up to the client.
pub fn client_key(ws: Workspace, key: &Key, modifiers: Modifiers) -> bool {
    let letter = |c: &str| matches!(key, Key::Character(k) if k.eq_ignore_ascii_case(c));
    match key {
        Key::Named(NamedKey::Enter) if modifiers.control() => ws.send(ws.active.get_untracked()),
        _ if modifiers.control() && letter("s") => ws.save(),
        _ => return false,
    }
    true
}
