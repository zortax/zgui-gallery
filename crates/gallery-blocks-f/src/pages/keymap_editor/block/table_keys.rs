use zgui::geom::{Css, CssPx, Point};
use zgui::prelude::*;
use zgui_ui::prelude::*;

use super::keymap::{HEAD_H, Keymap, ROW_H};
use super::model::Notice;

/// The table's keys. Up and Down move the active row, Page Up and Page Down by a screenful,
/// Home and End to either end. Enter or F2 records a new keybinding for it, Delete removes its
/// keybinding, Ctrl+C copies the command's identifier and Ctrl+Z undoes. Shift+F10 or the menu
/// key opens the row's context menu, and Escape answers a clash with Keep both.
pub fn on_key(
    keymap: Keymap,
    place: Option<ContextMenuPlace>,
    ev: &mut EventCx<'_, events::KeyDown>,
) {
    // Keys pressed on a heading or in the recorder are theirs.
    if ev.target != ev.current {
        return;
    }
    let cursor = keymap.cursor.get_untracked();
    let ctrl = ev.modifiers == Modifiers::CONTROL;
    let plain = ev.modifiers.is_empty();
    let letter =
        |wanted: &str| matches!(&ev.key, Key::Character(t) if t.eq_ignore_ascii_case(wanted));
    match &ev.key {
        Key::Named(NamedKey::ArrowUp) if plain => keymap.step(-1),
        Key::Named(NamedKey::ArrowDown) if plain => keymap.step(1),
        Key::Named(NamedKey::PageUp) if plain => keymap.step(-keymap.page()),
        Key::Named(NamedKey::PageDown) if plain => keymap.step(keymap.page()),
        Key::Named(NamedKey::Home) if plain => keymap.step(isize::MIN),
        Key::Named(NamedKey::End) if plain => keymap.step(isize::MAX),
        Key::Named(NamedKey::Enter | NamedKey::F2) if plain => {
            if let Some(id) = cursor {
                keymap.begin_edit(id);
            }
        }
        Key::Named(NamedKey::Delete) if plain => {
            if let Some(id) = cursor {
                keymap.remove(id);
            }
        }
        Key::Named(NamedKey::Escape) if plain => {
            if !matches!(keymap.notice.get_untracked(), Notice::Conflict { .. }) {
                return;
            }
            keymap.keep_both();
        }
        Key::Named(NamedKey::F10) if ev.modifiers == Modifiers::SHIFT => open_menu(keymap, place),
        Key::Named(NamedKey::ContextMenu) => open_menu(keymap, place),
        _ if ctrl && letter("z") => keymap.undo(),
        _ if ctrl && letter("c") => {
            if let Some(id) = cursor {
                keymap.copy_id(id);
            }
        }
        _ => return,
    }
    ev.prevent_default();
    ev.stop_propagation();
}

/// Opens the context menu under the active row's command, as a right press there would.
fn open_menu(keymap: Keymap, place: Option<ContextMenuPlace>) {
    let (Some(place), Some(at)) = (
        place,
        keymap
            .cursor
            .get_untracked()
            .and_then(|id| keymap.listing.with_untracked(|l| l.at.get(&id).copied())),
    ) else {
        return;
    };
    keymap.reveal(keymap.cursor.get_untracked().unwrap_or_default());
    let scale = keymap.port.scale();
    let Some(port) = keymap.port.window_bounds() else {
        return;
    };
    let scrolled = keymap.port.scroll_offset().y.0 / scale;
    let x = port.origin.x.0 / scale + 32.0;
    let y = port.origin.y.0 / scale + HEAD_H + (at as f32 + 1.0) * ROW_H - scrolled;
    place.open_at(Point::<CssPx, Css>::new(CssPx(x), CssPx(y)));
}
