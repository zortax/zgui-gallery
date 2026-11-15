use zgui::prelude::*;
use zgui::{component, view};

use super::channel::Channel;
use super::channel_track::ChannelTrackProps;
use super::lab::Lab;
use super::number_field::NumberFieldProps;
use super::scrub_label::ScrubLabelProps;

/// One channel: the letter that scrubs, the slider and the field, and the unit in a slot of
/// its own so every row's field lines up.
#[component]
pub fn ChannelRow(
    lab: Lab,
    channel: Channel,
    /// Drawn as one of the tall strips under the plane.
    #[prop(default = false)]
    strip: bool,
) -> impl IntoView {
    view! {
        row(class = "lab-channel", attr:data-size = if strip { "strip" } else { "row" }) {
            ScrubLabel(lab = lab, channel = channel)
            ChannelTrack(lab = lab, channel = channel, strip = strip)
            NumberField(lab = lab, channel = channel)
            text(class = "lab-channel__unit") {{channel.unit()}}
        }
    }
}
