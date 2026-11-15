use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("gallery.css");

const PHOTOS: [(&str, &str); 4] = [
    (
        concat!(env!("CARGO_MANIFEST_DIR"), "/assets/scenes/dusk.png"),
        "Ridge at dusk",
    ),
    (
        concat!(env!("CARGO_MANIFEST_DIR"), "/assets/scenes/ocean.png"),
        "Low tide",
    ),
    (
        concat!(env!("CARGO_MANIFEST_DIR"), "/assets/scenes/dunes.png"),
        "Erg Chebbi",
    ),
    (
        concat!(env!("CARGO_MANIFEST_DIR"), "/assets/scenes/aurora.png"),
        "Northern lights",
    ),
];

#[component]
pub fn AspectRatioGallery() -> impl IntoView {
    install_stylesheet("example-aspect-ratio-gallery", CSS);

    view! {
        box(class = "photo-grid") {
            {PHOTOS
                .iter()
                .map(|(src, title)| {
                    view! {
                        column(class = "photo") {
                            AspectRatio(ratio = 1.0, class = "photo__frame") {
                                image(src = *src, class = "photo__image", a11y:label = *title)
                            }
                            text(class = "photo__title") {{*title}}
                        }
                    }
                    .into_view()
                })
                .collect::<Vec<_>>()}
        }
    }
}
