use zgui::prelude::*;
use zgui::{component, view};

use super::mixer::Mixer;

/// The clip light over a meter. It latches when the channel goes over 0 dBFS and stays lit
/// until it is clicked, which also forgets the channel's highest peak.
#[component]
pub fn ClipLight(mixer: Mixer, channel: usize) -> impl IntoView {
    let clip = mixer.channel(channel).meter.clip;
    view! {
        control(
            class = "mx-clip",
            attr:data-on = move || clip.get().then(|| "true".to_owned()),
            a11y:role = {Role::Button},
            a11y:label = format!("Clear {} clip", mixer.track(channel).name),
            on:click = move |_| mixer.reset_meter(channel)
        )
    }
}
