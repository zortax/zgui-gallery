use zgui::prelude::*;
use zgui::{component, view};

use super::data::MASTER;
use super::mixer::Mixer;
use super::strip_toggle::StripToggleProps;

/// The master's buttons: mute, a mono check of the mix, and dim, which turns the monitors down
/// 20 dB without moving the fader.
#[component]
pub fn MasterButtons(mixer: Mixer) -> impl IntoView {
    let mute = mixer.channel(MASTER).mute;
    view! {
        row(class = "mx-buttons") {
            StripToggle(
                glyph = "M",
                label = "Mute master",
                kind = "mute",
                on = Signal::derive_local(move || mute.get()),
                class = "mx-toggle--master-mute",
                on:click = move |_| mixer.toggle_mute(MASTER)
            )
            StripToggle(
                glyph = "Mono",
                label = "Sum the master to mono",
                kind = "master",
                on = Signal::derive_local(move || mixer.mono.get()),
                class = "mx-toggle--mono",
                on:click = move |_| mixer.toggle_mono()
            )
            StripToggle(
                glyph = "Dim",
                label = "Dim the master by 20 dB",
                kind = "master",
                on = Signal::derive_local(move || mixer.dim.get()),
                class = "mx-toggle--dim",
                on:click = move |_| mixer.toggle_dim()
            )
        }
    }
}
