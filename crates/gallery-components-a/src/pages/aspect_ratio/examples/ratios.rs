use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("ratio.css");

const RATIOS: [(f32, &str, &str); 4] = [
    (1.0, "1 : 1", "Avatars, album art"),
    (4.0 / 3.0, "4 : 3", "Photos, slides"),
    (16.0 / 9.0, "16 : 9", "Video, covers"),
    (21.0 / 9.0, "21 : 9", "Banners"),
];

#[component]
pub fn AspectRatioRatios() -> impl IntoView {
    install_stylesheet("example-aspect-ratio", CSS);

    view! {
        box(class = "ratio-grid") {
            {RATIOS
                .iter()
                .map(|(ratio, name, use_for)| {
                    view! {
                        column(class = "ratio-case") {
                            AspectRatio(ratio = *ratio) {
                                box(class = "ratio-tile") {{*name}}
                            }
                            text(class = "ratio-caption") {{*use_for}}
                        }
                    }
                    .into_view()
                })
                .collect::<Vec<_>>()}
        }
    }
}
