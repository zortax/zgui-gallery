use zgui::prelude::*;
use zgui::{component, view};

use super::notes::{is_black, name};
use super::piano::{BLACK_WIDTH, whites};
use super::pointer::flag;
use super::synth::Synth;

/// One key, placed by its note: a white key in its column, a black key centred on the edge
/// between two whites. A held key lights up, and the keys the computer keyboard reaches carry
/// their letter.
#[component]
pub fn PianoKey(synth: Synth, note: u8) -> impl IntoView {
    let whites = whites();
    let count = whites.len() as f64;
    let black = is_black(note);
    let column = whites.iter().filter(|white| **white < note).count() as f64;
    let (left, width) = if black {
        (
            column / count - BLACK_WIDTH / count / 2.0,
            BLACK_WIDTH / count,
        )
    } else {
        (column / count, 1.0 / count)
    };
    let lit = move || synth.keys.held.get() & (1 << note) != 0;
    let letter = move || {
        synth
            .letter_for(note)
            .map(|c| c.to_ascii_uppercase().to_string())
            .unwrap_or_default()
    };
    // The C keys are named, so the keyboard can be read at a glance.
    let label = if note.is_multiple_of(12) {
        name(note)
    } else {
        String::new()
    };

    view! {
        box(
            class = if black { "syn-key syn-key--black" } else { "syn-key syn-key--white" },
            style:left = format!("{:.4}%", left * 100.0),
            style:width = format!("{:.4}%", width * 100.0),
            attr:data-on = move || flag(lit()),
            a11y:hidden = true
        ) {
            text(class = "syn-key__letter") {{move || letter()}}
            text(class = "syn-key__name") {{label}}
        }
    }
}
