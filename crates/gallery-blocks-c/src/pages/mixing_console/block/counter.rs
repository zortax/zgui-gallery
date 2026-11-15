use zgui::prelude::*;
use zgui::{component, view};

use super::mixer::Mixer;

/// The position display: bars, beats and ticks over the timecode, in tabular mono figures with
/// fixed zero-padding, so the counter keeps its width on every frame.
#[component]
pub fn Counter(mixer: Mixer) -> impl IntoView {
    let transport = mixer.transport;
    view! {
        row(class = "mx-counter", a11y:role = {Role::Status}, a11y:label = "Position") {
            column(class = "mx-counter__cell") {
                text(class = "mx-counter__value mx-counter__bars") {{move || transport.position()}}
                text(class = "mx-counter__unit") {"Bar · beat · tick"}
            }
            box(class = "mx-counter__divider")
            column(class = "mx-counter__cell") {
                text(class = "mx-counter__value mx-counter__time") {{move || transport.timecode()}}
                text(class = "mx-counter__unit") {"Timecode · 30 fps"}
            }
        }
    }
}
