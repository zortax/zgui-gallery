use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("rows.css");

#[component]
pub fn SliderSteps() -> impl IntoView {
    install_stylesheet("example-slider-rows", CSS);
    let opacity = RwSignal::new_local(80.0);
    let zoom = RwSignal::new_local(1.0);
    let heat = RwSignal::new_local(21.0);

    view! {
        column(class = "slider-rows") {
            column(class = "slider-row") {
                row(class = "slider-row__head") {
                    text {"Opacity · step 10"}
                    text(class = "slider-row__value") {{move || format!("{:.0}%", opacity.get())}}
                }
                Slider(value = opacity, step = 10.0, label = "Opacity")
            }
            column(class = "slider-row") {
                row(class = "slider-row__head") {
                    text {"Zoom · 0.25× to 4×, step 0.25"}
                    text(class = "slider-row__value") {{move || format!("{:.2}×", zoom.get())}}
                }
                Slider(value = zoom, min = 0.25, max = 4.0, step = 0.25, label = "Zoom")
            }
            column(class = "slider-row") {
                row(class = "slider-row__head") {
                    text {"Thermostat · 16 to 30 °C, step 0.5"}
                    text(class = "slider-row__value") {{move || format!("{:.1} °C", heat.get())}}
                }
                Slider(value = heat, min = 16.0, max = 30.0, step = 0.5, label = "Thermostat")
            }
        }
    }
}
