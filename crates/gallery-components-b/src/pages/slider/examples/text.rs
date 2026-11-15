use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("text.css");

#[component]
pub fn SliderText() -> impl IntoView {
    install_stylesheet("example-slider-text", CSS);
    let size = RwSignal::new_local(16.0);
    let leading = RwSignal::new_local(1.5);
    let width = RwSignal::new_local(420.0);
    let reset = move || {
        size.set(16.0);
        leading.set(1.5);
        width.set(420.0);
    };

    view! {
        row(class = "reader") {
            column(class = "reader__controls") {
                Setting(name = "Text size", value = size, range = (12.0, 24.0, 1.0), unit = "px")
                Setting(name = "Line height", value = leading, range = (1.0, 2.2, 0.1), unit = "")
                Setting(name = "Width", value = width, range = (280.0, 560.0, 20.0), unit = "px")
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Sm,
                    on:click = move |_| reset()
                ) {"Reset"}
            }
            text(
                class = "reader__page",
                style:font-size = move || Some(format!("{}px", size.get())),
                style:line-height = move || Some(format!("{}", leading.get())),
                style:width = move || Some(format!("{}px", width.get()))
            ) {
                "It was the best of times, it was the worst of times, it was the age of wisdom, \
                 it was the age of foolishness, it was the epoch of belief, it was the epoch of \
                 incredulity, it was the season of Light, it was the season of Darkness."
            }
        }
    }
}

/// A named slider with its value and unit beside the name.
#[component]
fn Setting(
    name: &'static str,
    value: RwSignal<f64, zgui::reactive::LocalStorage>,
    /// The minimum, the maximum and the step.
    range: (f64, f64, f64),
    unit: &'static str,
) -> impl IntoView {
    let (min, max, step) = range;
    let places = if step < 1.0 { 1 } else { 0 };
    let shown = move || format!("{:.*}{unit}", places, value.get());
    view! {
        column(class = "reader__setting") {
            row(class = "reader__head") {
                text {{name}}
                text(class = "reader__value") {{shown}}
            }
            Slider(value = value, min = min, max = max, step = step, label = name)
        }
    }
}
