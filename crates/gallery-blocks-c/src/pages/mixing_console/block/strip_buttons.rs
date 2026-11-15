use zgui::prelude::*;
use zgui::{component, view};

use super::mixer::Mixer;
use super::strip_toggle::StripToggleProps;

/// Mute, solo and record-arm. The FX return cannot record, so its arm button is disabled.
#[component]
pub fn StripButtons(mixer: Mixer, channel: usize) -> impl IntoView {
    let ch = mixer.channel(channel);
    let name = mixer.track(channel).name;
    let recording = Signal::derive_local(move || mixer.transport.recording.get());
    view! {
        row(class = "mx-buttons") {
            StripToggle(
                glyph = "M",
                label = format!("Mute {name}"),
                kind = "mute",
                on = Signal::derive_local(move || ch.mute.get()),
                class = "mx-toggle--mute",
                on:click = move |_| mixer.toggle_mute(channel)
            )
            StripToggle(
                glyph = "S",
                label = format!("Solo {name}"),
                kind = "solo",
                on = Signal::derive_local(move || ch.solo.get()),
                class = "mx-toggle--solo",
                on:click = move |_| mixer.toggle_solo(channel)
            )
            StripToggle(
                glyph = "R",
                label = format!("Arm {name} for recording"),
                kind = "arm",
                on = Signal::derive_local(move || ch.arm.get()),
                disabled = !Mixer::can_arm(channel),
                blink = recording,
                class = "mx-toggle--arm",
                on:click = move |_| mixer.toggle_arm(channel)
            )
        }
    }
}
