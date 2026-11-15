use zgui::prelude::*;
use zgui::{component, view};

use super::fx_unit::FxUnitProps;
use super::synth::Synth;

/// The effects, in the order the sound goes through them.
#[component]
pub fn FxStrip(synth: Synth) -> impl IntoView {
    view! {
        column(class = "syn-panel syn-fx", attr:data-accent = "fx") {
            row(class = "syn-head") {
                text(class = "syn-head__title") {"Effects"}
                text(class = "syn-head__tag") {"Chorus → Delay → Reverb"}
            }
            row(class = "syn-fx__units") {
                FxUnit(synth = synth, fx = 0)
                FxUnit(synth = synth, fx = 1)
                FxUnit(synth = synth, fx = 2)
            }
        }
    }
}
