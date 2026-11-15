use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("state.css");

#[component]
pub fn SelectUncontrolled() -> impl IntoView {
    install_stylesheet("example-select-state", CSS);
    let chosen = RwSignal::new_local(String::from("—"));
    let open = RwSignal::new_local(false);

    view! {
        column(class = "doc-stack") {
            // The select owns its value; the callbacks only observe it.
            Select(
                default_value = "medium",
                on_change = UnsyncCallback::new(move |value: String| chosen.set(value)),
                on_open_change = UnsyncCallback::new(move |is_open: bool| open.set(is_open))
            ) {
                SelectTrigger(label = "Priority") {
                    SelectValue()
                }
                SelectContent {
                    SelectItem(value = "urgent") {"Urgent"}
                    SelectItem(value = "high") {"High"}
                    SelectItem(value = "medium") {"Medium"}
                    SelectItem(value = "low") {"Low"}
                }
            }
            row(class = "select-state") {
                text {"on_change"}
                text(class = "select-state__value") {{move || chosen.get()}}
                text {"on_open_change"}
                text(class = "select-state__value") {{move || open.get().to_string()}}
            }
        }
    }
}
