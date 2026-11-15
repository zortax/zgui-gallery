use zgui::prelude::*;

use super::repo::Repo;

/// What a key does while the history has focus. Returns whether it was handled.
pub fn history_key(repo: Repo, ev: &EventCx<'_, events::KeyDown>) -> bool {
    let page = repo.page_rows().saturating_sub(1).max(1) as isize;
    match &ev.key {
        Key::Named(NamedKey::ArrowUp) => repo.step(-1),
        Key::Named(NamedKey::ArrowDown) => repo.step(1),
        Key::Named(NamedKey::PageUp) => repo.step(-page),
        Key::Named(NamedKey::PageDown) => repo.step(page),
        Key::Named(NamedKey::Home) => repo.select_at(0),
        Key::Named(NamedKey::End) => repo.select_at(usize::MAX),
        _ => return false,
    }
    true
}

/// What a key does while the staging lists have focus. Space moves the selected file to the
/// other list.
pub fn staging_key(repo: Repo, ev: &EventCx<'_, events::KeyDown>) -> bool {
    match &ev.key {
        Key::Named(NamedKey::ArrowUp) => repo.step_pick(-1),
        Key::Named(NamedKey::ArrowDown) => repo.step_pick(1),
        Key::Named(NamedKey::Home) => repo.step_pick(isize::MIN),
        Key::Named(NamedKey::End) => repo.step_pick(isize::MAX),
        key if matches!(key, Key::Named(NamedKey::Space | NamedKey::Enter))
            || key.as_str() == Some(" ") =>
        {
            let Some(entry) = repo.picked.get_untracked() else {
                return false;
            };
            repo.toggle(&entry);
        }
        _ => return false,
    }
    if let Some(row) = repo.picked_row.get_untracked() {
        row.scroll_to(ScrollTarget::IntoView, ScrollBehavior::Instant);
    }
    true
}
