use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::album_cover::AlbumCoverProps;
use super::data::ALBUMS;
use super::player::Player;

/// The albums as a carousel. Pressing one plays it from the start.
#[component]
pub fn AlbumShelf(player: Player) -> impl IntoView {
    let slides = ALBUMS
        .iter()
        .enumerate()
        .map(|(i, album)| {
            let album = *album;
            let playing = move || player.album.get() == i;
            view! {
                CarouselItem(class = "music-shelf__slide") {
                    control(
                        class = "music-album",
                        tabindex = Focus::Sequential,
                        a11y:role = {Role::Button},
                        a11y:label = format!("Play {} by {}", album.title, album.artist),
                        attr:data-playing = move || playing().then(|| "true".to_owned()),
                        on:click = move |_| player.play_album(i)
                    ) {
                        AlbumCover(album = album)
                        text(class = "music-album__title") {{album.title}}
                        text(class = "music-album__artist") {
                            {format!("{} · {}", album.artist, album.year)}
                        }
                    }
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>();

    view! {
        column(class = "music-shelf") {
            row(class = "music-section-head") {
                text(class = "music-section-head__title") {"Albums"}
            }
            Carousel(label = "Albums", class = "music-shelf__carousel") {
                CarouselContent {{slides}}
                CarouselPrevious(label = "Earlier albums")
                CarouselNext(label = "More albums")
            }
        }
    }
}
