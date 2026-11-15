use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::Orientation;

const CSS: &str = include_str!("pairs.css");

#[component]
pub fn RadioGroupHorizontal() -> impl IntoView {
    install_stylesheet("example-radio-group-pairs", CSS);

    view! {
        // A horizontal group lays the choices out in a row and moves with ← and →.
        RadioGroup(
            default_value = "monthly",
            orientation = Orientation::Horizontal,
            label = "Billing period",
            class = "radio-pairs--row"
        ) {
            row(class = "radio-pair") {
                RadioGroupItem(value = "monthly", label = "Monthly")
                text {"Monthly"}
            }
            row(class = "radio-pair") {
                RadioGroupItem(value = "yearly", label = "Yearly")
                text {"Yearly · save 20%"}
            }
        }
    }
}
