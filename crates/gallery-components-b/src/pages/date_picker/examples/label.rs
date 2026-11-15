use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("label.css");
const TODAY: Date = Date::clamped(2026, 10, 15);

#[component]
pub fn DatePickerLabel() -> impl IntoView {
    install_stylesheet("example-date-picker-label", CSS);
    let name = NodeRef::new();
    let trigger = NodeRef::new();

    view! {
        column(class = "dp-label") {
            // `control` lets a press on the label focus the trigger; `labelled_by` names it.
            Label(node_ref = name, control = trigger) {"Move-in date"}
            DatePicker(
                node_ref = trigger,
                labelled_by = name,
                today = TODAY,
                placeholder = "Pick a date"
            )
            text(class = "dp-label__hint") {"Keys are handed over from 10:00."}
        }
    }
}
