use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("label.css");

#[component]
pub fn SliderLabel() -> impl IntoView {
    install_stylesheet("example-slider-label", CSS);
    let name = NodeRef::new();
    let control = NodeRef::new();
    let temperature = RwSignal::new_local(0.7);

    view! {
        column(class = "slider-label") {
            row(class = "slider-label__head") {
                Label(node_ref = name, control = control) {"Temperature"}
                text(class = "slider-label__value") {{move || format!("{:.2}", temperature.get())}}
            }
            Slider(
                node_ref = control,
                labelled_by = name,
                value = temperature,
                min = 0.0,
                max = 2.0,
                step = 0.05
            )
            text(class = "slider-label__hint") {"Higher values give more varied answers."}
        }
    }
}
