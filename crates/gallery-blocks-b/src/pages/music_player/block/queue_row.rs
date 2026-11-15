use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::data::{ALBUMS, clock};
use super::equalizer::EqualizerProps;
use super::player::Player;

/// One track of the queue: its number, or bars dancing while it plays. The heart of a liked
/// track has its place in every row and only shows when the track is liked, so liking one
/// never narrows its title.
#[component]
pub fn QueueRow(player: Player, album: usize, track: usize) -> impl IntoView {
    let song = ALBUMS[album].tracks[track];
    let artist = ALBUMS[album].artist;
    let current = move || player.album.get() == album && player.track.get() == track;
    let liked = move || player.is_liked(album, track);

    view! {
        control(
            class = "music-row",
            tabindex = Focus::Sequential,
            a11y:role = {Role::Button},
            a11y:label = format!("Play {}", song.title),
            attr:data-current = move || current().then(|| "true".to_owned()),
            on:click = move |_| player.play_track(track)
        ) {
            box(class = "music-row__lead") {
                if move || current() {
                    Equalizer(playing = player.playing)
                } else {
                    text(class = "music-row__number") {{(track + 1).to_string()}}
                }
            }
            column(class = "music-row__text") {
                text(class = "music-row__title") {{song.title}}
                text(class = "music-row__artist") {{artist}}
            }
            box(
                class = "music-row__liked",
                attr:data-liked = move || liked().then(|| "true".to_owned())
            ) {
                Lucide(icon = lucide::HEART, size = IconSize::Sm)
            }
            text(class = "music-row__length") {{clock(song.length)}}
        }
    }
}
