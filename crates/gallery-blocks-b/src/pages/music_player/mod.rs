//! The Music Player block.

mod block;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use block::music_player::MusicPlayerProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const FILES: &[SourceFile] = sources![
    "block/music_player.rs",
    "block/player.rs",
    "block/album_shelf.rs",
    "block/album_cover.rs",
    "block/queue_list.rs",
    "block/queue_row.rs",
    "block/equalizer.rs",
    "block/now_playing.rs",
    "block/scrubber.rs",
    "block/transport.rs",
    "block/volume_control.rs",
    "block/data.rs",
    "block/block.css",
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Music Player",
            lead = "An album carousel, a play queue and a now-playing panel with a scrubber, \
                transport controls and volume.",
            trail = vec!["Blocks", "Media"],
            wide = true
        ) {
            Example(files = FILES, center = false, padded = false, height = "680px") {
                MusicPlayer()
            }
            Section(title = "Built with") {
                row(class = "doc-row") {
                    PageLink(to = "carousel") {"Carousel"}
                    PageLink(to = "slider") {"Slider"}
                    PageLink(to = "toggle") {"Toggle"}
                    PageLink(to = "button") {"Button"}
                    PageLink(to = "scroll-area") {"Scroll Area"}
                }
            }
        }
    }
}
