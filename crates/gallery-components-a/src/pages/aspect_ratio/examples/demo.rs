use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("ratio.css");

const DUSK: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/scenes/dusk.png");

#[component]
pub fn AspectRatioDemo() -> impl IntoView {
    install_stylesheet("example-aspect-ratio", CSS);

    view! {
        box(class = "ratio-frame") {
            AspectRatio(ratio = 16.0 / 9.0) {
                image(src = DUSK, class = "ratio-image", a11y:label = "Mountains at dusk")
            }
        }
    }
}
