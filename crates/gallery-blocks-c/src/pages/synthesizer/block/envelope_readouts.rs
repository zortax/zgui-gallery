use zgui::prelude::*;
use zgui::{component, view};

use super::format::format;
use super::param::{Param, Stage};
use super::pointer::flag;
use super::synth::Synth;

/// The envelope's four values, each in a slot of fixed width: attack, decay and release as
/// times, sustain as a level. The slots of the stage being edited light up.
#[component]
pub fn EnvelopeReadouts(
    synth: Synth,
    env: usize,
    active: RwSignal<Option<Stage>, LocalStorage>,
) -> impl IntoView {
    let slots = Stage::ALL
        .map(|stage| {
            let param = Param::Env(env, stage);
            // The decay's handle also sets the sustain, so both light for it.
            let lit = move || match active.get() {
                Some(Stage::Decay) => matches!(stage, Stage::Decay | Stage::Sustain),
                other => other == Some(stage),
            };
            view! {
                row(class = "syn-readout", attr:data-active = move || flag(lit())) {
                    text(class = "syn-readout__label") {{param.spec().short}}
                    text(class = "syn-readout__value") {
                        {move || format(param, synth.sound.get(param), false)}
                    }
                }
            }
            .into_view()
        })
        .into_iter()
        .collect::<Vec<_>>();

    view! {
        row(class = "syn-readouts") {
            {slots}
        }
    }
}
