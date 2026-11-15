use zgui::prelude::*;
use zgui::{component, view};

use super::channel_strip::ChannelStripProps;
use super::data::TRACKS;
use super::mixer::Mixer;

/// The track strips, side by side in a region that scrolls sideways when the desk is narrower
/// than they are. `overflow-x: scroll` keeps the scrollbar's room at all times, so the strips
/// are the same height whether the desk overflows or not.
#[component]
pub fn StripsPane(mixer: Mixer) -> impl IntoView {
    let strips = (0..TRACKS)
        .map(|channel| view! { ChannelStrip(mixer = mixer, channel = channel) }.into_view())
        .collect::<Vec<_>>();
    view! {
        box(class = "mx-strips", a11y:role = {Role::Group}, a11y:label = "Tracks") {
            row(class = "mx-strips__row") {
                {strips}
            }
        }
    }
}
