use zgui::prelude::*;
use zgui::{component, view};

use super::channel::Channel;
use super::channel_row::ChannelRowProps;
use super::color_plane::ColorPlaneProps;
use super::lab::Lab;
use super::scale_strip::ScaleStripProps;

/// The middle of the window: the plane, the hue and opacity strips, and the scale.
#[component]
pub fn PickerPane(lab: Lab) -> impl IntoView {
    view! {
        column(class = "lab-picker") {
            ColorPlane(lab = lab)
            column(class = "lab-strips") {
                ChannelRow(lab = lab, channel = Channel::Hue, strip = true)
                ChannelRow(lab = lab, channel = Channel::Alpha, strip = true)
            }
            ScaleStrip(lab = lab)
        }
    }
}
