use zgui::prelude::*;

use super::mixer::Mixer;

/// The desk's keys: Space plays and stops, R records, L loops, Home goes back to the start,
/// M and S mute and solo the selected strips, Ctrl+A selects every strip, Escape clears the
/// selection, Alt+S clears every solo and Ctrl+Backspace resets the meters. A focused fader,
/// knob or field keeps the keys it uses itself.
pub fn handle(mixer: Mixer, ev: &mut EventCx<'_, events::KeyDown>) {
    if zgui::view::focus_is_text_entry() {
        return;
    }
    let transport = mixer.transport;
    let control = ev.modifiers.control();
    let handled = match &ev.key {
        Key::Named(NamedKey::Space) if !control => {
            mixer.toggle_play();
            true
        }
        Key::Named(NamedKey::Home) if !control => {
            transport.rewind();
            true
        }
        Key::Named(NamedKey::Escape) => {
            mixer.clear_selection();
            true
        }
        Key::Named(NamedKey::Backspace) if control => {
            mixer.reset_meters();
            true
        }
        Key::Character(c) => match (c.to_lowercase().as_str(), control, ev.modifiers.alt()) {
            ("a", true, _) => {
                mixer.select_all();
                true
            }
            ("s", false, true) => {
                mixer.clear_solos();
                true
            }
            (_, true, _) | (_, _, true) => false,
            ("r", ..) => {
                transport.toggle_record();
                true
            }
            ("l", ..) => {
                transport.toggle_loop();
                true
            }
            ("m", ..) => {
                mixer.toggle_selected(|ch| ch.mute);
                true
            }
            ("s", ..) => {
                mixer.toggle_selected(|ch| ch.solo);
                true
            }
            _ => false,
        },
        _ => false,
    };
    if handled {
        ev.prevent_default();
        ev.stop_propagation();
    }
}
