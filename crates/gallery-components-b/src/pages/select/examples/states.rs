use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("widths.css");

#[component]
pub fn SelectStates() -> impl IntoView {
    install_stylesheet("example-select-widths", CSS);

    view! {
        row(class = "select-row") {
            Select(default_value = "standard") {
                SelectTrigger(label = "Shipping", class = "select-w") {
                    SelectValue()
                }
                SelectContent {
                    SelectItem(value = "standard") {"Standard (3–5 days)"}
                    SelectItem(value = "express") {"Express (1–2 days)"}
                    // A disabled item is shown but skipped by the arrow keys.
                    SelectItem(value = "same-day", disabled = true) {"Same day — unavailable"}
                }
            }
            Select(default_value = "eu-central") {
                SelectTrigger(label = "Region", disabled = true, class = "select-w") {
                    SelectValue()
                }
                SelectContent {
                    SelectItem(value = "eu-central") {"EU Central"}
                }
            }
            Select {
                SelectTrigger(label = "Department", invalid = true, class = "select-w") {
                    SelectValue(placeholder = "Required")
                }
                SelectContent {
                    SelectItem(value = "eng") {"Engineering"}
                    SelectItem(value = "design") {"Design"}
                }
            }
        }
    }
}
