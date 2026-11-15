use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::album_cover::AlbumCoverProps;
use super::player::Player;
use super::scrubber::ScrubberProps;
use super::transport::TransportProps;
use super::volume_control::VolumeControlProps;

/// The panel for the track that is playing: its cover, its name, the scrubber and the
/// controls.
#[component]
pub fn NowPlaying(player: Player) -> impl IntoView {
    let liked = Binding::controlled(
        Signal::derive_local(move || player.is_liked(player.album.get(), player.track.get())),
        move |_| player.toggle_like(),
    );
    // The cover is rebuilt when the album changes, so its entrance animation plays again.
    let album = move || vec![player.album.get()];

    view! {
        column(class = "music-now", a11y:role = {Role::Region}, a11y:label = "Now playing") {
            text(class = "music-now__label") {"Now playing"}
            for index in move || album(), key = |i: &usize| *i {
                box(class = "music-now__art") {
                    AlbumCover(album = super::data::ALBUMS[index], size = "xl")
                }
            }
            row(class = "music-now__titles") {
                column(class = "music-now__text") {
                    text(class = "music-now__track") {{move || player.current().title}}
                    text(class = "music-now__artist") {
                        {move || {
                            let album = player.current_album();
                            format!("{} — {}", album.artist, album.title)
                        }}
                    }
                }
                Toggle(
                    pressed = liked,
                    size = ToggleSize::Sm,
                    label = "Like",
                    class = "music-now__like"
                ) {
                    Lucide(icon = lucide::HEART)
                }
            }
            Scrubber(player = player)
            Transport(player = player)
            VolumeControl(player = player)
        }
    }
}
