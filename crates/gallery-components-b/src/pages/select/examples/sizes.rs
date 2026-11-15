use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("widths.css");

#[component]
pub fn SelectSizes() -> impl IntoView {
    install_stylesheet("example-select-widths", CSS);

    view! {
        row(class = "select-row") {
            Select(default_value = "day") {
                SelectTrigger(size = SelectTriggerSize::Sm, label = "Range", class = "select-w") {
                    SelectValue()
                }
                SelectContent {
                    SelectItem(value = "day") {"Last 24 hours"}
                    SelectItem(value = "week") {"Last 7 days"}
                    SelectItem(value = "month") {"Last 30 days"}
                }
            }
            Select(default_value = "day") {
                SelectTrigger(label = "Range", class = "select-w") {
                    SelectValue()
                }
                SelectContent {
                    SelectItem(value = "day") {"Last 24 hours"}
                    SelectItem(value = "week") {"Last 7 days"}
                    SelectItem(value = "month") {"Last 30 days"}
                }
            }
        }
    }
}
