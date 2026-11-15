use zgui::prelude::*;
use zgui::{component, view};

use super::mixer::Mixer;
use super::taper;

/// The fader's gain and the meter's highest peak, each in a slot of fixed width with tabular
/// figures. Double-clicking the gain puts the fader back at unity; clicking the peak forgets
/// it, and the clip with it.
#[component]
pub fn StripReadouts(mixer: Mixer, channel: usize) -> impl IntoView {
    let ch = mixer.channel(channel);
    view! {
        row(class = "mx-readouts") {
            box(
                class = "mx-readout mx-readout--gain",
                a11y:hidden = true,
                on:double_click = move |_| mixer.reset_gain(channel)
            ) {
                {move || taper::format_gain(ch.gain.get())}
            }
            control(
                class = "mx-readout mx-readout--peak",
                // Red for as long as the clip light is lit: both latch, and clear together.
                attr:data-over = move || ch.meter.clip.get().then(|| "true".to_owned()),
                a11y:role = {Role::Button},
                a11y:label = format!("Clear {} peak", mixer.track(channel).name),
                on:click = move |_| mixer.reset_meter(channel)
            ) {
                {move || taper::format_gain(ch.meter.max.get())}
            }
        }
    }
}
