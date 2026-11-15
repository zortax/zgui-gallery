use zgui::prelude::*;
use zgui::{component, view};

use super::octave_control::OctaveControlProps;
use super::piano::PianoProps;
use super::synth::Synth;

/// The keyboard along the bottom: where the computer keys sit, and three octaves to play with
/// the pointer.
#[component]
pub fn KeyboardPanel(synth: Synth) -> impl IntoView {
    view! {
        row(class = "syn-panel syn-keys") {
            OctaveControl(synth = synth)
            Piano(synth = synth)
        }
    }
}
