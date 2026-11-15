use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("demo.css");
/// zgui-ui reads no clock: "today" is whatever the application says it is.
const TODAY: Date = Date::clamped(2026, 10, 15);

#[component]
pub fn DatePickerDemo() -> impl IntoView {
    install_stylesheet("example-date-picker-demo", CSS);
    let name = NodeRef::new();
    let due = RwSignal::new_local(None::<Date>);

    view! {
        column(class = "dp-demo") {
            Label(node_ref = name) {"Payment due"}
            DatePicker(
                value = due,
                today = TODAY,
                labelled_by = name,
                placeholder = "Pick a date",
                class = "dp-demo__picker"
            )
            text(class = "dp-demo__hint") {
                {move || match due.get() {
                    Some(date) => {
                        let days = date.to_days() - TODAY.to_days();
                        format!("Net {days} · the invoice will show {}", date.to_iso())
                    }
                    None => "Invoices default to net 30.".to_owned(),
                }}
            }
        }
    }
}
