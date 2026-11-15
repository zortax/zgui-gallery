use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("widths.css");

const AURORA: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/scenes/aurora.png");

#[component]
pub fn AspectRatioWidths() -> impl IntoView {
    install_stylesheet("example-aspect-ratio-widths", CSS);

    view! {
        row(class = "widths") {
            {[120, 200, 320]
                .iter()
                .map(|width| {
                    let width = format!("{width}px");
                    view! {
                        column(class = "widths__case", style:width = Some(width.clone())) {
                            AspectRatio(ratio = 16.0 / 9.0) {
                                image(src = AURORA, class = "widths__image", a11y:hidden = true)
                            }
                            text(class = "widths__caption") {{width}}
                        }
                    }
                    .into_view()
                })
                .collect::<Vec<_>>()}
        }
    }
}
