use zgui::prelude::*;

use super::kb::{Kb, Place};

/// The block's own shortcuts, wherever the focus is in it, the editor included.
///
/// Ctrl+P opens the quick switcher, Ctrl+N makes a note, Ctrl+E shows or hides the preview,
/// Ctrl+G opens the graph, Ctrl+W closes the tab, Ctrl+Page Up and Page Down switch tabs, and
/// Ctrl+Alt+Left and Right go back and forward. Answers whether the key was one of them.
pub fn shortcut(kb: Kb, key: &Key, modifiers: Modifiers) -> bool {
    if !modifiers.primary() {
        return false;
    }
    match key {
        Key::Named(NamedKey::ArrowLeft) if modifiers.alt() => kb.go_back(),
        Key::Named(NamedKey::ArrowRight) if modifiers.alt() => kb.go_forward(),
        Key::Named(NamedKey::PageUp) => kb.cycle_tab(-1),
        Key::Named(NamedKey::PageDown) => kb.cycle_tab(1),
        Key::Character(text) if !modifiers.alt() => match text.to_ascii_lowercase().as_str() {
            "p" | "o" => kb.open_switcher(""),
            "n" => kb.new_note(),
            "e" => kb.toggle_split(),
            "g" => match kb.place.get_untracked() {
                Place::Graph => kb.go_back(),
                Place::Note(_) => kb.show_graph(),
            },
            "w" => {
                if let (Place::Note(_), Some(id)) =
                    (kb.place.get_untracked(), kb.active.get_untracked())
                {
                    kb.close_tab(id);
                }
            }
            _ => return false,
        },
        _ => return false,
    }
    true
}

/// The block root's key listener: the shortcuts, for keys that nothing inside used.
pub fn on_key(kb: Kb, ev: &mut EventCx<'_, events::KeyDown>) {
    if shortcut(kb, &ev.key, ev.modifiers) {
        ev.prevent_default();
        ev.stop_propagation();
    }
}

/// The tree's keys. The tree keeps the focus; the keys walk its rows.
///
/// Up and Down move between rows, Home and End to the first and last. Right unfolds a folder or
/// steps into it, Left folds it or steps out to the folder of a note. Enter opens a note (with
/// Ctrl, in a new tab) or folds a folder, and F2 renames the row.
pub fn on_tree_key(kb: Kb, ev: &mut EventCx<'_, events::KeyDown>) {
    if kb.renaming.get_untracked().is_some() || ev.target != ev.current {
        return;
    }
    match &ev.key {
        Key::Named(NamedKey::ArrowUp) => kb.step_cursor(-1),
        Key::Named(NamedKey::ArrowDown) => kb.step_cursor(1),
        Key::Named(NamedKey::Home) => kb.step_cursor(i32::MIN),
        Key::Named(NamedKey::End) => kb.step_cursor(i32::MAX),
        Key::Named(NamedKey::ArrowLeft) if !ev.modifiers.alt() => kb.cursor_out(),
        Key::Named(NamedKey::ArrowRight) if !ev.modifiers.alt() => kb.cursor_in(),
        Key::Named(NamedKey::Enter | NamedKey::Space) => {
            if let Some(entry) = kb.cursor.get_untracked() {
                kb.activate(entry, ev.modifiers.primary());
            }
        }
        Key::Named(NamedKey::F2) => kb.renaming.set(kb.cursor.get_untracked()),
        _ => return,
    }
    ev.prevent_default();
    ev.stop_propagation();
}

/// The tab strip's keys: Left and Right switch to the tab beside, Home and End to the first
/// and last, and Delete closes the tab.
pub fn on_tabs_key(kb: Kb, ev: &mut EventCx<'_, events::KeyDown>) {
    if ev.modifiers.primary() || ev.modifiers.alt() {
        return;
    }
    let tabs = kb.tabs.get_untracked();
    match &ev.key {
        Key::Named(NamedKey::ArrowLeft) => kb.cycle_tab(-1),
        Key::Named(NamedKey::ArrowRight) => kb.cycle_tab(1),
        Key::Named(NamedKey::Home) => {
            if let Some(&first) = tabs.first() {
                kb.switch_tab(first);
            }
        }
        Key::Named(NamedKey::End) => {
            if let Some(&last) = tabs.last() {
                kb.switch_tab(last);
            }
        }
        Key::Named(NamedKey::Delete) => {
            if let Some(id) = kb.active.get_untracked() {
                kb.close_tab(id);
            }
        }
        _ => return,
    }
    ev.prevent_default();
    ev.stop_propagation();
}
