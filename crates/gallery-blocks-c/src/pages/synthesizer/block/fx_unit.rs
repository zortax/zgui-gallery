use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::knob::KnobProps;
use super::param::Param;
use super::pointer::flag;
use super::synth::Synth;

const NAMES: [&str; 3] = ["Chorus", "Delay", "Reverb"];

/// One effect: a switch that bypasses it and its two knobs. Bypassed, the unit dims, and its
/// knobs stay where they are and can still be set.
#[component]
pub fn FxUnit(synth: Synth, fx: usize) -> impl IntoView {
    let on = synth.sound.fx_on[fx];
    let name = NodeRef::new();
    view! {
        row(class = "syn-fx-unit", attr:data-off = move || flag(!on.get())) {
            column(class = "syn-fx-unit__head") {
                label(node_ref = name, class = "syn-fx-unit__name") {{NAMES[fx]}}
                Switch(checked = on, size = SwitchSize::Sm, labelled_by = name)
            }
            row(class = "syn-row syn-fx-unit__knobs") {
                Knob(synth = synth, param = Param::Fx(fx, 0))
                Knob(synth = synth, param = Param::Fx(fx, 1))
            }
        }
    }
}
