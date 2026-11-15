use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::{ALBUMS, clock};
use super::player::Player;
use super::queue_row::QueueRowProps;

/// The open album's tracks. The playing one is highlighted and pressing any other plays it.
#[component]
pub fn QueueList(player: Player) -> impl IntoView {
    let rows = move || {
        let album = player.album.get();
        (0..ALBUMS[album].tracks.len())
            .map(|track| (album, track))
            .collect::<Vec<_>>()
    };
    let total = move || {
        let album = player.current_album();
        let seconds: u32 = album.tracks.iter().map(|t| t.length).sum();
        format!("{} tracks · {}", album.tracks.len(), clock(seconds))
    };

    view! {
        column(class = "music-queue") {
            row(class = "music-section-head") {
                text(class = "music-section-head__title") {"Up next"}
                text(class = "music-section-head__meta") {{move || total()}}
            }
            ScrollArea(class = "music-queue__scroll", label = "Queue") {
                column(class = "music-queue__rows") {
                    for key in move || rows(), key = |k: &(usize, usize)| *k {
                        QueueRow(player = player, album = key.0, track = key.1)
                    }
                }
            }
        }
    }
}
