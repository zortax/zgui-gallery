use zgui::prelude::*;
use zgui::{component, view};

use super::envelope_graph::EnvelopeGraphProps;
use super::envelope_readouts::EnvelopeReadoutsProps;
use super::param::Stage;
use super::synth::Synth;

/// One envelope (0 the amp's, 1 the filter's): its curve with three points to drag, and its
/// four values in fixed slots under it. The stage being dragged or hovered lights its slot.
#[component]
pub fn EnvelopePanel(synth: Synth, env: usize) -> impl IntoView {
    let active = RwSignal::new_local(None::<Stage>);
    let (title, note) = [("Amp envelope", "ENV 1"), ("Filter envelope", "ENV 2")][env];

    view! {
        column(class = "syn-panel syn-env", attr:data-accent = ["amp", "fenv"][env]) {
            row(class = "syn-head") {
                text(class = "syn-head__title") {{title}}
                text(class = "syn-head__tag") {{note}}
            }
            EnvelopeGraph(synth = synth, env = env, active = active)
            EnvelopeReadouts(synth = synth, env = env, active = active)
        }
    }
}
