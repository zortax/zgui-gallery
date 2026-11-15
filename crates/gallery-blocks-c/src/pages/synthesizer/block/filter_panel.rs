use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::filter_response::FilterResponseProps;
use super::kinds::FilterType;
use super::knob::KnobProps;
use super::param::Param;
use super::synth::Synth;

/// The filter: its type, its response drawn live with a point to drag, and four knobs.
#[component]
pub fn FilterPanel(synth: Synth) -> impl IntoView {
    let kind = synth.sound.filter;
    // A toggle group can be emptied by pressing its lit item; a filter always has a type, so
    // an empty choice is ignored.
    let types = Binding::controlled(
        Signal::derive_local(move || vec![kind.get().key().to_owned()]),
        move |picked: Vec<String>| {
            if let Some(choice) = picked.first().and_then(|key| FilterType::from_key(key)) {
                kind.set(choice);
            }
        },
    );

    let items = FilterType::options()
        .into_iter()
        .map(|(key, label)| {
            view! {
                ToggleGroupItem(value = key, label = label) {
                    {key.to_uppercase()}
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>();

    view! {
        column(class = "syn-panel syn-filter", attr:data-accent = "filter") {
            row(class = "syn-head") {
                text(class = "syn-head__title") {"Filter"}
                ToggleGroup(
                    value = types,
                    variant = ToggleVariant::Outline,
                    size = ToggleSize::Sm,
                    label = "Filter type",
                    class = "syn-filter__types"
                ) {
                    {items}
                }
            }
            FilterResponse(synth = synth)
            row(class = "syn-row") {
                Knob(synth = synth, param = Param::Cutoff)
                Knob(synth = synth, param = Param::Resonance)
                Knob(synth = synth, param = Param::Drive)
                Knob(synth = synth, param = Param::FilterEnv)
            }
        }
    }
}
