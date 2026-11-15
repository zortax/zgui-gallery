use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("video.css");

const OCEAN: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/scenes/ocean.png");

#[component]
pub fn AspectRatioVideo() -> impl IntoView {
    install_stylesheet("example-aspect-ratio-video", CSS);

    view! {
        column(class = "video") {
            AspectRatio(ratio = 16.0 / 9.0, class = "video__frame") {
                // One child fills the box; the overlay is positioned inside it.
                box(class = "video__stage") {
                    image(src = OCEAN, class = "video__poster", a11y:hidden = true)
                    box(class = "video__shade")
                    Button(
                        size = ButtonSize::IconLg,
                        class = "video__play",
                        a11y:label = "Play video"
                    ) {
                        Lucide(icon = lucide::PLAY)
                    }
                    Badge(class = "video__length") {"12:48"}
                }
            }
            column(class = "video__meta") {
                text(class = "video__title") {"Building a native settings screen with zgui-ui"}
                text(class = "video__channel") {"zgui · 24k views · 3 days ago"}
            }
        }
    }
}
