use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("item.css");

struct Track {
    title: &'static str,
    artist: &'static str,
    cover: &'static str,
    length: &'static str,
}

const TRACKS: [Track; 4] = [
    Track {
        title: "Dusk over the Ridge",
        artist: "Pale Harbour · Long Shadows",
        cover: concat!(env!("CARGO_MANIFEST_DIR"), "/assets/scenes/dusk.png"),
        length: "3:42",
    },
    Track {
        title: "Low Tide",
        artist: "Marlow Fen · Saltwater",
        cover: concat!(env!("CARGO_MANIFEST_DIR"), "/assets/scenes/ocean.png"),
        length: "4:15",
    },
    Track {
        title: "Erg",
        artist: "The Caravan Set · Sandglass",
        cover: concat!(env!("CARGO_MANIFEST_DIR"), "/assets/scenes/dunes.png"),
        length: "5:03",
    },
    Track {
        title: "Northern Lights",
        artist: "Aurelia · Polar Night",
        cover: concat!(env!("CARGO_MANIFEST_DIR"), "/assets/scenes/aurora.png"),
        length: "3:58",
    },
];

#[component]
pub fn ItemImages() -> impl IntoView {
    install_stylesheet("example-item", CSS);

    view! {
        ItemGroup(class = "item-panel", a11y:label = "Up next") {
            {TRACKS
                .iter()
                .map(|track| {
                    view! {
                        Item(size = ItemSize::Sm) {
                            ItemMedia(variant = ItemMediaVariant::Image) {
                                image(src = track.cover, a11y:hidden = true)
                            }
                            ItemContent {
                                ItemTitle {{track.title}}
                                ItemDescription {{track.artist}}
                            }
                            ItemContent {
                                text(class = "item-muted-text") {{track.length}}
                            }
                            ItemActions {
                                Button(
                                    variant = ButtonVariant::Ghost,
                                    size = ButtonSize::IconSm,
                                    a11y:label = format!("Play {}", track.title)
                                ) {
                                    Lucide(icon = lucide::PLAY)
                                }
                            }
                        }
                    }
                    .into_view()
                })
                .collect::<Vec<_>>()}
        }
    }
}
