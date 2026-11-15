use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::chord::{Chord, Stroke};

/// A keybinding as keycaps: one group per stroke, so Ctrl+K Ctrl+S reads as two presses.
#[component]
pub fn ChordChips(chord: Chord) -> impl IntoView {
    view! {
        row(class = "keymap-chips") {
            {{chord
                .strokes()
                .map(|stroke| view! { StrokeChips(stroke = stroke) }.into_view())
                .collect::<Vec<_>>()}}
        }
    }
}

/// One stroke's keycaps: the modifiers, then the key.
#[component]
pub fn StrokeChips(stroke: Stroke) -> impl IntoView {
    view! {
        KbdGroup(class = "keymap-stroke") {
            {{stroke
                .caps()
                .into_iter()
                .map(|cap| view! { Kbd(class = "keymap-kbd") {{cap}} }.into_view())
                .collect::<Vec<_>>()}}
        }
    }
}
