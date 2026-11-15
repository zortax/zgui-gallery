use zgui::prelude::*;
use zgui::{component, view};

use super::notes::{HIGHEST, LOWEST, is_black};
use super::piano_key::PianoKeyProps;
use super::pointer::fraction;
use super::synth::Synth;

/// How far down the keyboard the black keys reach, and how wide they are against a white key.
pub const BLACK_DEPTH: f64 = 0.62;
pub const BLACK_WIDTH: f64 = 0.6;

/// The white notes, left to right.
pub fn whites() -> Vec<u8> {
    (LOWEST..=HIGHEST).filter(|note| !is_black(*note)).collect()
}

/// Which note is under a point of the keyboard, and how hard a press there plays it: lower on
/// a key is louder, as on a real one. The keys are drawn as elements but hit-tested here, so a
/// drag can slide from key to key while the keyboard holds the pointer.
fn note_at(x: f64, y: f64) -> (u8, f64) {
    let whites = whites();
    let count = whites.len() as f64;
    if y < BLACK_DEPTH {
        for (at, white) in whites.iter().enumerate() {
            let black = white + 1;
            let edge = (at + 1) as f64 / count;
            if is_black(black) && black <= HIGHEST && (x - edge).abs() < BLACK_WIDTH / count / 2.0 {
                return (black, 0.35 + 0.65 * y / BLACK_DEPTH);
            }
        }
    }
    let at = ((x * count) as usize).min(whites.len() - 1);
    (whites[at], 0.35 + 0.65 * y)
}

/// Three octaves, C2 to C5, played by pressing and dragging across the keys. The keyboard
/// captures the pointer on the press, follows it from key to key, and lets the last note go
/// when the button comes up.
#[component]
pub fn Piano(synth: Synth) -> impl IntoView {
    let board = NodeRef::new();
    let pressing = StoredValue::new_local(false);
    let play = move |x: f32, y: f32| {
        if let Some((fx, fy)) = fraction(board, x, y) {
            let (note, velocity) = note_at(fx, fy);
            synth.pointer_note(Some(note), velocity);
        }
    };
    let keys = (LOWEST..=HIGHEST)
        .map(|note| view! { PianoKey(synth = synth, note = note) }.into_view())
        .collect::<Vec<_>>();

    view! {
        box(
            node_ref = board,
            class = "syn-piano",
            a11y:role = {Role::Group},
            a11y:label = "Keyboard, C2 to C5",
            on:pointer_down = move |ev| {
                if !ev.primary {
                    return;
                }
                ev.capture_pointer();
                pressing.set_value(true);
                play(ev.position.x.0, ev.position.y.0);
            },
            on:pointer_move = move |ev| {
                if pressing.get_value() {
                    play(ev.position.x.0, ev.position.y.0);
                }
            },
            on:pointer_up = move |ev| {
                if pressing.get_value() {
                    ev.release_pointer();
                    pressing.set_value(false);
                    synth.pointer_note(None, 0.0);
                }
            },
            on:pointer_cancel = move |ev| {
                ev.release_pointer();
                pressing.set_value(false);
                synth.pointer_note(None, 0.0);
            }
        ) {
            {keys}
        }
    }
}
