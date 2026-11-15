use zgui::prelude::*;
use zgui::{component, view};

use super::fader_section::FaderSectionProps;
use super::insert_slots::InsertSlotsProps;
use super::knob::KnobProps;
use super::mixer::Mixer;
use super::param::Param;
use super::route_select::RouteSelectProps;
use super::send_knobs::SendKnobsProps;
use super::strip_buttons::StripButtonsProps;
use super::strip_header::StripHeaderProps;
use super::strip_readouts::StripReadoutsProps;

/// One track's channel strip, top to bottom in signal order: input, inserts, sends, pan, the
/// fader with its meter, and the channel buttons. Every part has a fixed height, so the faders
/// of all the strips line up. Selection and the solo dimming change only colours and opacity.
#[component]
pub fn ChannelStrip(mixer: Mixer, channel: usize) -> impl IntoView {
    let track = mixer.track(channel);
    let pan = Param::Pan(channel);
    let selected = move || mixer.selection.get().contains(channel);
    view! {
        column(
            class = "mx-strip",
            attr:data-selected = move || selected().then(|| "true".to_owned()),
            attr:data-dimmed = move || mixer.dimmed(channel).then(|| "true".to_owned())
        ) {
            StripHeader(mixer = mixer, channel = channel)
            column(class = "mx-strip__body") {
                RouteSelect(mixer = mixer, channel = channel)
                InsertSlots(mixer = mixer, channel = channel)
                SendKnobs(mixer = mixer, channel = channel)
                Knob(
                    mixer = mixer,
                    param = pan,
                    label = pan.label(track.name),
                    class = "mx-knob--pan"
                )
                FaderSection(mixer = mixer, channel = channel)
                StripReadouts(mixer = mixer, channel = channel)
                StripButtons(mixer = mixer, channel = channel)
            }
        }
    }
}
