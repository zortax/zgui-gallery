use zgui::prelude::*;
use zgui::{component, view};

use super::data::SENDS;
use super::knob::KnobProps;
use super::mixer::Mixer;
use super::param::Param;

/// The two sends, A to the plate reverb and B to the tempo delay, both on the FX return. The
/// return cannot send to itself, so its knobs are there but disabled.
#[component]
pub fn SendKnobs(mixer: Mixer, channel: usize) -> impl IntoView {
    let name = mixer.track(channel).name;
    let disabled = !Mixer::can_send(channel);
    let knobs = SENDS
        .iter()
        .enumerate()
        .map(|(bus, &(letter, _))| {
            let param = Param::Send(channel, bus);
            view! {
                Knob(
                    mixer = mixer,
                    param = param,
                    label = param.label(name),
                    caption = letter,
                    disabled = disabled,
                    class = "mx-knob--send"
                )
            }
            .into_view()
        })
        .collect::<Vec<_>>();
    view! {
        row(class = "mx-sends") {
            {knobs}
        }
    }
}
