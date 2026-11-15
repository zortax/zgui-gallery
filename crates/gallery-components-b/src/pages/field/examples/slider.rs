use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("slider.css");

#[component]
pub fn FieldSlider() -> impl IntoView {
    install_stylesheet("example-field-slider", CSS);
    let budget = RwSignal::new_local(2400.0);

    view! {
        Field {
            row(class = "field-slider__head") {
                FieldTitle {"Monthly budget"}
                text(class = "field-slider__value") {{move || format!("${:.0}", budget.get())}}
            }
            Slider(value = budget, min = 500.0, max = 10_000.0, step = 100.0, label = "Budget")
            FieldDescription {"We'll pause your campaigns before you go over."}
        }
    }
}
