use zgui::prelude::*;

use super::studio::Studio;
use super::tool::Tool;

/// The editor's keys, as in Aseprite. A focused text field keeps the keys it uses itself, and
/// a focused button or toggle keeps Enter and the arrows, which belong to the editor while the
/// canvas, or nothing, has focus. Space pans while the pointer is over the canvas, whatever
/// has focus.
pub fn key_down(studio: Studio, stage: NodeRef, ev: &mut EventCx<'_, events::KeyDown>) {
    if zgui::view::focus_is_text_entry() {
        return;
    }
    let control = ev.modifiers.control();
    let shift = ev.modifiers.shift();
    let alt = ev.modifiers.alt();
    let ours = ev.target == ev.current || stage.get() == Some(ev.target);
    let handled = match &ev.key {
        Key::Named(NamedKey::Space) if !ours && studio.cursor.with_untracked(Option::is_none) => {
            false
        }
        Key::Named(
            NamedKey::Enter
            | NamedKey::ArrowLeft
            | NamedKey::ArrowRight
            | NamedKey::ArrowUp
            | NamedKey::ArrowDown,
        ) if !ours => false,
        // Held, not toggled: Space pans and Alt picks colours until the key comes up.
        Key::Named(NamedKey::Space) => {
            Studio::put(studio.spacebar, true);
            true
        }
        Key::Named(NamedKey::Alt) => {
            Studio::put(studio.alt, true);
            true
        }
        Key::Named(NamedKey::Enter) => {
            studio.toggle_play();
            true
        }
        Key::Named(NamedKey::ArrowLeft) => {
            studio.step_frame(false);
            true
        }
        Key::Named(NamedKey::ArrowRight) => {
            studio.step_frame(true);
            true
        }
        Key::Named(NamedKey::ArrowUp | NamedKey::ArrowDown) => {
            step_layer(studio, ev.key == Key::Named(NamedKey::ArrowUp));
            true
        }
        Key::Named(NamedKey::Delete | NamedKey::Backspace) => {
            studio.erase_selection();
            true
        }
        Key::Named(NamedKey::Escape) => {
            let had = studio.selection.with_untracked(Option::is_some);
            studio.deselect();
            had
        }
        Key::Named(NamedKey::F2) => {
            studio.renaming.set(Some(studio.layer.get_untracked()));
            true
        }
        Key::Named(NamedKey::F3) => {
            studio.onion.update(|on| *on = !*on);
            true
        }
        _ => {
            let Key::Character(c) = &ev.key_without_modifiers else {
                return;
            };
            let c = c.as_str().to_lowercase();
            if control {
                command(studio, &c, shift)
            } else if alt && c == "n" {
                studio.add_frame(true);
                true
            } else if shift && c == "n" {
                studio.add_layer();
                true
            } else {
                letter(studio, &c)
            }
        }
    };
    if handled {
        ev.prevent_default();
        ev.stop_propagation();
    }
}

pub fn key_up(studio: Studio, ev: &mut EventCx<'_, events::KeyUp>) {
    match ev.key {
        Key::Named(NamedKey::Space) => Studio::put(studio.spacebar, false),
        Key::Named(NamedKey::Alt) => Studio::put(studio.alt, false),
        _ => {}
    }
}

fn command(studio: Studio, c: &str, shift: bool) -> bool {
    match (c, shift) {
        ("z", false) => studio.undo(),
        ("z", true) | ("y", _) => studio.redo(),
        ("a", _) => studio.select_all(),
        ("d", _) => studio.deselect(),
        ("=" | "+", _) => studio.zoom_step(true, None),
        ("-", _) => studio.zoom_step(false, None),
        ("0", _) => studio.zoom_to_fit(),
        _ => return false,
    }
    true
}

fn letter(studio: Studio, c: &str) -> bool {
    match c {
        "x" => studio.swap_colours(),
        "[" => studio.brush.update(|b| *b = b.saturating_sub(1).max(1)),
        "]" => studio.brush.update(|b| *b = (*b + 1).min(4)),
        "," => studio.step_frame(false),
        "." => studio.step_frame(true),
        _ => match c.chars().next().and_then(Tool::from_shortcut) {
            Some(tool) => Studio::put(studio.tool, tool),
            None => return false,
        },
    }
    true
}

/// Makes the layer above or below the active one active.
fn step_layer(studio: Studio, up: bool) {
    let id = studio.layer.get_untracked();
    let next = studio.layers.with_untracked(|l| {
        let at = l.iter().position(|l| l.id == id)?;
        let to = if up { at + 1 } else { at.checked_sub(1)? };
        l.get(to).map(|l| l.id)
    });
    if let Some(next) = next {
        studio.select_layer(next);
    }
}
