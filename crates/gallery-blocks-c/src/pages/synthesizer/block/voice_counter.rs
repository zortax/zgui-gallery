use zgui::prelude::*;
use zgui::{component, view};

use super::data::POLYPHONY;
use super::pointer::flag;
use super::synth::Synth;

/// How many voices are sounding, released ones still ringing included, out of how many the
/// synth has, in the output panel's heading. The figures are zero-padded and tabular, so the
/// slot never changes width.
#[component]
pub fn VoiceCounter(synth: Synth) -> impl IntoView {
    let voices = synth.live.voices;
    view! {
        row(class = "syn-voices", attr:data-busy = move || flag(voices.get() > 0)) {
            text(class = "syn-stat__label") {"Voices"}
            text(class = "syn-stat__value") {
                {move || format!("{:02} / {POLYPHONY}", voices.get())}
            }
        }
    }
}
