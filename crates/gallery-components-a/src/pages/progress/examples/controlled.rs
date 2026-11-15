use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("controlled.css");

#[component]
pub fn ProgressControlled() -> impl IntoView {
    install_stylesheet("example-progress-controlled", CSS);
    let value = RwSignal::new_local(40.0_f64);
    let step = move |by: f64| value.update(|v| *v = (*v + by).clamp(0.0, 100.0));

    view! {
        column(class = "volume") {
            row(class = "volume__row") {
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::IconSm,
                    a11y:label = "Decrease",
                    disabled = Signal::derive_local(move || value.get() <= 0.0),
                    on:click = move |_| step(-10.0)
                ) {
                    Lucide(icon = lucide::MINUS)
                }
                Progress(value = Signal::derive_local(move || Some(value.get())), label = "Level")
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::IconSm,
                    a11y:label = "Increase",
                    disabled = Signal::derive_local(move || value.get() >= 100.0),
                    on:click = move |_| step(10.0)
                ) {
                    Lucide(icon = lucide::PLUS)
                }
            }
            text(class = "volume__value") {{move || format!("{:.0}%", value.get())}}
        }
    }
}
