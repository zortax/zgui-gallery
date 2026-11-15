use core::time::Duration;

use zgui::prelude::*;
use zgui::view::time::IntervalHandle;
use zgui::{component, view};

use super::album_shelf::AlbumShelfProps;
use super::now_playing::NowPlayingProps;
use super::player::Player;
use super::queue_list::QueueListProps;

/// A music player: albums to choose from, the queue, and the track that is playing.
#[component]
pub fn MusicPlayer() -> impl IntoView {
    install_stylesheet("block-music-player", include_str!("block.css"));
    let player = Player::new();

    // Playback time advances once a second. This is periodic behaviour, not animation, so a
    // timer is right for it. The handle is kept for the component's lifetime: dropping it
    // stops the clock.
    let clock = StoredValue::new_local(None::<IntervalHandle>);
    clock.set_value(Some(set_interval(Duration::from_secs(1), move || {
        player.tick()
    })));

    view! {
        row(class = "music") {
            column(class = "music__main") {
                row(class = "music__header") {
                    column(class = "music__heading") {
                        text(class = "music__title") {"Listen now"}
                        text(class = "music__subtitle") {"New releases and your recent albums."}
                    }
                }
                AlbumShelf(player = player)
                QueueList(player = player)
            }
            NowPlaying(player = player)
        }
    }
}
