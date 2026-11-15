use zgui::prelude::*;
use zgui::{component, view};

/// Four bars that rise and fall while music plays. The motion is a CSS keyframe animation;
/// pausing sets `animation-play-state` so the bars freeze where they are.
#[component]
pub fn Equalizer(playing: RwSignal<bool, LocalStorage>) -> impl IntoView {
    view! {
        row(
            class = "music-eq",
            attr:data-paused = move || (!playing.get()).then(|| "true".to_owned()),
            a11y:hidden = true
        ) {
            box(class = "music-eq__bar music-eq__bar--1")
            box(class = "music-eq__bar music-eq__bar--2")
            box(class = "music-eq__bar music-eq__bar--3")
            box(class = "music-eq__bar music-eq__bar--4")
        }
    }
}
