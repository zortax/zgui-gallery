use zgui::prelude::*;
use zgui::{component, view};

use super::mixer::Mixer;

/// The strip's name under its track colour. Clicking it selects the strip; Ctrl-click adds it
/// to the selection or takes it out, and Shift-click selects a run. Selected faders move
/// together. The master's name is the same header, disabled.
#[component]
pub fn StripHeader(mixer: Mixer, channel: usize) -> impl IntoView {
    let track = mixer.track(channel);
    let number = if Mixer::is_master(channel) {
        "ST".to_owned()
    } else {
        format!("{:02}", channel + 1)
    };
    let selectable = !Mixer::is_master(channel);
    view! {
        control(
            class = "mx-head",
            tabindex = Focus::Sequential,
            // The master is never part of a selection; its name stays, as a label.
            state:disabled = !selectable,
            a11y:disabled = !selectable,
            a11y:role = {Role::Button},
            a11y:label = format!("Select {}", track.name),
            a11y:toggled_on = move || mixer.selection.get().contains(channel),
            on:click = move |ev| {
                if selectable {
                    mixer.select(channel, ev.modifiers);
                }
            }
        ) {
            box(class = "mx-head__color", style:background-color = track.color)
            row(class = "mx-head__line") {
                text(class = "mx-head__number") {{number}}
                text(class = "mx-head__name") {{track.name}}
            }
        }
    }
}
