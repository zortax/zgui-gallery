use zgui::prelude::*;
use zgui::{component, view};

use super::clip_light::ClipLightProps;
use super::meter_bar::MeterBarProps;
use super::mixer::Mixer;

/// A channel's stereo meter: the clip light, then the left and right bars. The master's is the
/// same meter with wider bars, through its class.
#[component]
pub fn LevelMeter(
    mixer: Mixer,
    channel: usize,
    #[prop(into, optional)] class: Classes,
) -> impl IntoView {
    let meter = mixer.channel(channel).meter;
    view! {
        column(class = "mx-meter", class = class) {
            ClipLight(mixer = mixer, channel = channel)
            row(class = "mx-meter__bars", a11y:hidden = true) {
                MeterBar(level = meter.level[0], hold = meter.hold[0])
                MeterBar(level = meter.level[1], hold = meter.hold[1])
            }
        }
    }
}
