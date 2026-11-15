use zgui::prelude::*;

use super::darkroom::Darkroom;
use super::marks::{ColorLabel, Flag};
use super::modes::Zoom;

/// The developer's keys, as in Lightroom: ← and → move through the filmstrip, 0–5 rate, 6–9
/// label, P, X and U flag, \ compares, R crops, Z zooms, Ctrl+Z and Ctrl+Shift+Z undo and
/// redo. A focused slider or text field keeps the keys it uses itself.
pub fn handle(room: Darkroom, ev: &mut EventCx<'_, events::KeyDown>) {
    if zgui::view::focus_is_text_entry() || ev.modifiers.alt() {
        return;
    }
    let handled = match &ev.key {
        Key::Character(c) if ev.modifiers.control() => {
            match (c.to_lowercase().as_str(), ev.modifiers.shift()) {
                ("z", false) => {
                    room.undo();
                    true
                }
                ("z", true) | ("y", _) => {
                    room.redo();
                    true
                }
                _ => false,
            }
        }
        _ if ev.modifiers.control() => false,
        Key::Named(NamedKey::ArrowLeft) => {
            room.step_photo(-1);
            true
        }
        Key::Named(NamedKey::ArrowRight) => {
            room.step_photo(1);
            true
        }
        Key::Named(NamedKey::Escape) if room.cropping.get_untracked() => {
            room.toggle_crop();
            true
        }
        Key::Named(NamedKey::Enter) if room.cropping.get_untracked() => {
            room.toggle_crop();
            true
        }
        Key::Character(c) => character(room, c.as_str()),
        _ => false,
    };
    if handled {
        ev.prevent_default();
        ev.stop_propagation();
    }
}

fn character(room: Darkroom, c: &str) -> bool {
    let Some(ch) = c.chars().next() else {
        return false;
    };
    if let Some(stars) = ch.to_digit(10).filter(|d| *d <= 5) {
        room.set_stars(stars as u8);
        return true;
    }
    if let Some(label) = ColorLabel::ALL
        .into_iter()
        .find(|l| l.shortcut() == Some(ch))
    {
        room.toggle_label(label);
        return true;
    }
    match ch.to_ascii_lowercase() {
        'p' => room.set_flag(Flag::Pick),
        'x' => room.set_flag(Flag::Reject),
        'u' => room.set_flag(Flag::None),
        '\\' => room.compare.update(|on| *on = !*on),
        'r' => room.toggle_crop(),
        'z' if !room.cropping.get_untracked() => room.zoom.update(|zoom| {
            *zoom = match zoom {
                Zoom::Fit => Zoom::Actual,
                Zoom::Actual => Zoom::Fit,
            }
        }),
        _ => return false,
    }
    true
}
