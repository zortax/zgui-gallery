use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("rows.css");

#[component]
pub fn SliderDisabled() -> impl IntoView {
    install_stylesheet("example-slider-rows", CSS);

    view! {
        column(class = "slider-row") {
            row(class = "slider-row__head") {
                text {"Storage limit"}
                text(class = "slider-row__value") {"50 GB"}
            }
            Slider(
                default_value = 50.0,
                max = 200.0,
                step = 10.0,
                disabled = true,
                label = "Storage limit"
            )
            text(class = "slider-row__hint") {"Set by your administrator."}
        }
    }
}
