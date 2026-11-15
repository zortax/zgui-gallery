use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("wide.css");
const TODAY: Date = Date::clamped(2026, 10, 15);

#[component]
pub fn DatePickerStates() -> impl IntoView {
    install_stylesheet("example-date-picker-wide", CSS);

    view! {
        row(class = "dp-row") {
            DatePicker(
                label = "Start date",
                placeholder = "Select a start date",
                today = TODAY,
                class = "dp-wide"
            )
            DatePicker(
                label = "Signed on",
                default_value = Date::clamped(2026, 9, 30),
                class = "dp-wide"
            )
            DatePicker(
                label = "Locked date",
                default_value = Date::clamped(2026, 12, 31),
                disabled = true,
                class = "dp-wide"
            )
        }
    }
}
