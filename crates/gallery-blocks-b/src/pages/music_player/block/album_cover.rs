use zgui::prelude::*;
use zgui::{component, view};

use super::data::Album;

/// An album's cover art: its two colours as a gradient, with a soft disc and the title set
/// in the corner. `size` picks the class that sizes it.
#[component]
pub fn AlbumCover(
    album: Album,
    #[prop(into, default = "md".to_owned())] size: String,
) -> impl IntoView {
    let (from, to) = album.cover;
    let art = format!("linear-gradient(140deg, {from}, {to})");

    view! {
        box(
            class = "music-cover",
            attr:data-size = size,
            style:background-image = Some(art),
            a11y:hidden = true
        ) {
            box(class = "music-cover__disc")
            box(class = "music-cover__ring")
            text(class = "music-cover__title") {{album.title}}
        }
    }
}
