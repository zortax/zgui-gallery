//! Playing notes: from the on-screen keyboard, held by the pointer, and from the computer
//! keyboard, where the A–K row plays the white keys of one octave, the row above it the black
//! keys, and Z and X move the octave.

use zgui::prelude::*;

use super::synth::Synth;

/// The on-screen keyboard's lowest and highest notes: C2 to C5.
pub const LOWEST: u8 = 36;
pub const HIGHEST: u8 = 72;

/// The letters that play notes, and how many semitones each is above the octave's C.
pub const LETTERS: [(char, u8); 13] = [
    ('a', 0),
    ('w', 1),
    ('s', 2),
    ('e', 3),
    ('d', 4),
    ('f', 5),
    ('t', 6),
    ('g', 7),
    ('y', 8),
    ('h', 9),
    ('u', 10),
    ('j', 11),
    ('k', 12),
];

/// The octaves the computer keyboard can reach, so that all it plays is on screen.
pub const OCTAVES: (i32, i32) = (2, 4);

/// A note's name, such as `C3` or `F#4`.
pub fn name(note: u8) -> String {
    const NAMES: [&str; 12] = [
        "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
    ];
    format!(
        "{}{}",
        NAMES[usize::from(note % 12)],
        i32::from(note / 12) - 1
    )
}

pub fn is_black(note: u8) -> bool {
    matches!(note % 12, 1 | 3 | 6 | 8 | 10)
}

impl Synth {
    /// The note the computer keyboard's A plays.
    pub fn base_note(self) -> u8 {
        ((self.keys.octave.get() + 1) * 12) as u8
    }

    /// The letter that plays `note` at the current octave, for the hint on its key.
    pub fn letter_for(self, note: u8) -> Option<char> {
        let base = self.base_note();
        let offset = note.checked_sub(base)?;
        LETTERS
            .iter()
            .find(|(_, at)| *at == offset)
            .map(|(c, _)| *c)
    }

    pub fn shift_octave(self, by: i32) {
        self.keys
            .octave
            .update(|octave| *octave = (*octave + by).clamp(OCTAVES.0, OCTAVES.1));
    }

    /// A letter went down. Returns whether it plays a note.
    pub fn letter_down(self, letter: char) -> bool {
        let Some(&(_, offset)) = LETTERS.iter().find(|(c, _)| *c == letter) else {
            return false;
        };
        if self
            .keys
            .typed
            .with_value(|typed| typed.iter().any(|(c, _)| *c == letter))
        {
            return true;
        }
        let note = ((self.keys.octave.get_untracked() + 1) * 12) as u8 + offset;
        self.keys
            .typed
            .update_value(|typed| typed.push((letter, note)));
        self.note_on(note, 0.8);
        true
    }

    pub fn letter_up(self, letter: char) {
        let mut released = None;
        self.keys.typed.update_value(|typed| {
            if let Some(at) = typed.iter().position(|(c, _)| *c == letter) {
                released = Some(typed.remove(at).1);
            }
        });
        if let Some(note) = released {
            self.note_off(note);
        }
    }

    /// The pointer went down on a key, or slid onto another one while pressed.
    pub fn pointer_note(self, note: Option<u8>, velocity: f64) {
        let before = self.keys.pointer.get_value();
        if before == note {
            return;
        }
        self.keys.pointer.set_value(note);
        if let Some(old) = before {
            self.note_off(old);
        }
        if let Some(new) = note {
            self.note_on(new, velocity);
        }
    }

    fn note_on(self, note: u8, velocity: f64) {
        self.keys.held.update(|held| *held |= 1 << note);
        self.engine
            .update_value(|engine| engine.start(note, velocity));
        self.wake();
    }

    /// Lets a note go, unless the pointer or another key still holds it.
    fn note_off(self, note: u8) {
        let by_pointer = self.keys.pointer.get_value() == Some(note);
        let by_key = self
            .keys
            .typed
            .with_value(|typed| typed.iter().any(|(_, n)| *n == note));
        if by_pointer || by_key {
            return;
        }
        self.keys.held.update(|held| *held &= !(1 << note));
        self.engine.update_value(|engine| engine.release(note));
    }

    /// Lets go of every note the computer keys hold, as when focus leaves the synth and their
    /// keys could come up where it never hears them. A note under the pointer stays: its button
    /// coming up is still on its way.
    pub fn release_typed(self) {
        let typed = self.keys.typed.with_value(Clone::clone);
        self.keys.typed.set_value(Vec::new());
        for (_, note) in typed {
            self.note_off(note);
        }
    }
}
