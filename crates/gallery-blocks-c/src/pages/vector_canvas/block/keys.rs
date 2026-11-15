use zgui::prelude::*;

use super::shape::Kind;
use super::studio::Studio;
use super::tool::Tool;

/// The editor's keys, as in most design tools. A focused text field keeps the keys it uses
/// itself.
pub fn key_down(studio: Studio, ev: &mut EventCx<'_, events::KeyDown>) {
    if zgui::view::focus_is_text_entry() {
        return;
    }
    let control = ev.modifiers.control();
    let shift = ev.modifiers.shift();
    let step = if shift { 10.0 } else { 1.0 };
    let handled = match &ev.key {
        Key::Named(NamedKey::Space) => {
            // Held, not toggled: the pan lasts until the key comes up.
            studio.spacebar.set(true);
            true
        }
        Key::Named(NamedKey::ArrowLeft) => nudge(studio, -step, 0.0),
        Key::Named(NamedKey::ArrowRight) => nudge(studio, step, 0.0),
        Key::Named(NamedKey::ArrowUp) => nudge(studio, 0.0, -step),
        Key::Named(NamedKey::ArrowDown) => nudge(studio, 0.0, step),
        Key::Named(NamedKey::Delete | NamedKey::Backspace) => {
            studio.delete_selected();
            true
        }
        Key::Named(NamedKey::Escape) => escape(studio),
        Key::Named(NamedKey::Enter) => enter(studio),
        Key::Named(NamedKey::F2) => match studio.selection.get_untracked().as_slice() {
            [id] => {
                studio.renaming.set(Some(*id));
                true
            }
            _ => false,
        },
        _ => {
            let Key::Character(c) = &ev.key_without_modifiers else {
                return;
            };
            let c = c.as_str().to_lowercase();
            if control {
                command(studio, &c, shift)
            } else if shift {
                zoom_key(studio, &c)
            } else {
                match c.chars().next().and_then(Tool::from_shortcut) {
                    Some(tool) => {
                        studio.pick_tool(tool);
                        true
                    }
                    None => false,
                }
            }
        }
    };
    if handled {
        ev.prevent_default();
        ev.stop_propagation();
    }
}

pub fn key_up(studio: Studio, ev: &mut EventCx<'_, events::KeyUp>) {
    if ev.key == Key::Named(NamedKey::Space) {
        studio.spacebar.set(false);
    }
}

fn nudge(studio: Studio, dx: f64, dy: f64) -> bool {
    if studio.selection.with_untracked(Vec::is_empty) {
        return false;
    }
    studio.nudge(dx, dy);
    true
}

fn escape(studio: Studio) -> bool {
    if studio.pen.with_untracked(|p| !p.is_empty()) {
        studio.finish_pen(false);
    } else if studio.tool.get_untracked() != Tool::Move {
        studio.tool.set(Tool::Move);
    } else if !studio.selection.with_untracked(Vec::is_empty) {
        studio.clear_selection();
    } else {
        return false;
    }
    true
}

/// Enter finishes a pen path, or starts typing into the selected text layer.
fn enter(studio: Studio) -> bool {
    if studio.pen.with_untracked(|p| !p.is_empty()) {
        studio.finish_pen(false);
        return true;
    }
    match studio.single_untracked() {
        Some(shape) if shape.kind == Kind::Text && !shape.locked => {
            studio.editing.set(Some(shape.id));
            true
        }
        _ => false,
    }
}

fn command(studio: Studio, c: &str, shift: bool) -> bool {
    match (c, shift) {
        ("z", false) => studio.undo(),
        ("z", true) | ("y", _) => studio.redo(),
        ("d", _) => studio.duplicate_selected(),
        ("g", false) => studio.group_selected(),
        ("g", true) => studio.ungroup_selected(),
        ("a", _) => studio.select_all(),
        ("]", _) => studio.restack(true),
        ("[", _) => studio.restack(false),
        ("=" | "+", _) => studio.zoom_step(true),
        ("-", _) => studio.zoom_step(false),
        ("0", _) => studio.zoom_to(1.0, None),
        _ => return false,
    }
    true
}

/// Shift+0 is 100%, Shift+1 fits the page and Shift+2 the selection.
fn zoom_key(studio: Studio, c: &str) -> bool {
    match c {
        "0" | ")" => studio.zoom_to(1.0, None),
        "1" | "!" => studio.zoom_to_fit(),
        "2" | "@" => studio.zoom_to_selection(),
        _ => return false,
    }
    true
}
