use zgui::prelude::*;

use super::synth::Synth;

/// The plug-in's keys: the A–K row plays the white keys of an octave and the row above it the
/// black keys, Z and X move that octave down and up, and Ctrl+S saves the sound as a new
/// preset. A key held down repeats; only its first press starts the note. A text field keeps
/// its letters, and other chords with Ctrl or Alt are left for the application.
pub fn down(synth: Synth, ev: &mut EventCx<'_, events::KeyDown>) {
    if zgui::view::focus_is_text_entry() {
        return;
    }
    let Some(letter) = letter(&ev.key_without_modifiers) else {
        return;
    };
    if ev.modifiers.control() && letter == 's' {
        synth.library.saving.set(true);
        ev.prevent_default();
        ev.stop_propagation();
        return;
    }
    if ev.modifiers.control() || ev.modifiers.alt() {
        return;
    }
    let handled = match letter {
        'z' | 'x' => {
            if !ev.repeat {
                synth.shift_octave(if letter == 'z' { -1 } else { 1 });
            }
            true
        }
        letter => synth.letter_down(letter),
    };
    if handled {
        ev.prevent_default();
        ev.stop_propagation();
    }
}

/// A letter coming up lets its note go, wherever focus went in the meantime.
pub fn up(synth: Synth, ev: &mut EventCx<'_, events::KeyUp>) {
    if let Some(letter) = letter(&ev.key_without_modifiers) {
        synth.letter_up(letter);
    }
}

fn letter(key: &Key) -> Option<char> {
    match key {
        Key::Character(text) => {
            let mut chars = text.chars();
            let letter = chars.next()?.to_ascii_lowercase();
            chars.next().is_none().then_some(letter)
        }
        _ => None,
    }
}
