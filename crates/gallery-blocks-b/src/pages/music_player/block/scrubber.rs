use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::clock;
use super::player::Player;

/// Where in the track we are, as a slider that seeks, with the time gone and the time left.
#[component]
pub fn Scrubber(player: Player) -> impl IntoView {
    let left = move || {
        player
            .current()
            .length
            .saturating_sub(player.position.get() as u32)
    };
    // A slider's range is fixed when it is built, so it is rebuilt for every track.
    let track = move || vec![(player.album.get(), player.track.get())];

    view! {
        column(class = "music-scrubber") {
            for key in move || track(), key = |k: &(usize, usize)| *k {
                Slider(
                    value = player.position,
                    min = 0.0,
                    max = f64::from(super::data::ALBUMS[key.0].tracks[key.1].length),
                    step = 1.0,
                    label = "Seek",
                    class = "music-scrubber__slider"
                )
            }
            row(class = "music-scrubber__times") {
                text {{move || clock(player.position.get() as u32)}}
                text {
                    {move || format!("-{}", clock(left()))}
                }
            }
        }
    }
}
