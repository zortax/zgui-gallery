use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::choice_select::{ChoiceSelectProps, bind};
use super::kinds::LfoShape;
use super::knob::KnobProps;
use super::lfo_preview::LfoPreviewProps;
use super::param::Param;
use super::synth::Synth;

/// The LFO: its shape, its rate (in hertz, or a note value while synced to the tempo) and how
/// far it reaches. The rate knob keeps its place when sync is turned on; only its readout
/// changes, in the same slot.
#[component]
pub fn LfoPanel(synth: Synth) -> impl IntoView {
    let sound = synth.sound;
    let sync_label = NodeRef::new();
    view! {
        column(class = "syn-panel syn-lfo", attr:data-accent = "lfo") {
            row(class = "syn-head") {
                text(class = "syn-head__title") {"LFO 1"}
                row(class = "syn-head__end") {
                    label(node_ref = sync_label, class = "syn-head__label") {"Sync"}
                    Switch(checked = sound.sync, size = SwitchSize::Sm, labelled_by = sync_label)
                }
            }
            LfoPreview(synth = synth)
            row(class = "syn-row syn-lfo__controls") {
                ChoiceSelect(
                    value = bind(sound.lfo, LfoShape::key, LfoShape::from_key),
                    options = LfoShape::options,
                    label = "LFO shape",
                    class = "syn-lfo__shape"
                )
                Knob(synth = synth, param = Param::LfoRate)
                Knob(synth = synth, param = Param::LfoAmount)
            }
        }
    }
}
