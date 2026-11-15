use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("stepper.css");

#[component]
pub fn ButtonGroupStepper() -> impl IntoView {
    install_stylesheet("example-button-group-stepper", CSS);
    let seats = RwSignal::new_local(3_u32);

    view! {
        row(class = "stepper") {
            column(class = "stepper__label") {
                text(class = "stepper__title") {"Seats"}
                text(class = "stepper__hint") {
                    {move || format!("${} per month", seats.get() * 24)}
                }
            }
            ButtonGroup(a11y:label = "Seats") {
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::IconSm,
                    a11y:label = "Remove a seat",
                    disabled = Signal::derive_local(move || seats.get() <= 1),
                    on:click = move |_| seats.update(|n| *n -= 1)
                ) {
                    Lucide(icon = lucide::MINUS)
                }
                ButtonGroupText(class = "stepper__value") {{move || seats.get().to_string()}}
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::IconSm,
                    a11y:label = "Add a seat",
                    disabled = Signal::derive_local(move || seats.get() >= 20),
                    on:click = move |_| seats.update(|n| *n += 1)
                ) {
                    Lucide(icon = lucide::PLUS)
                }
            }
        }
    }
}
