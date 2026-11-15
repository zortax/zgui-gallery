use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("pairs.css");

#[component]
pub fn RadioGroupStates() -> impl IntoView {
    install_stylesheet("example-radio-group-pairs", CSS);
    let size = RwSignal::new_local(String::new());
    let missing = Signal::derive_local(move || size.with(String::is_empty));

    view! {
        row(class = "radio-states") {
            // One disabled choice: skipped by the arrow keys.
            RadioGroup(default_value = "standard", label = "Delivery") {
                row(class = "radio-pair") {
                    RadioGroupItem(value = "standard", label = "Standard")
                    text {"Standard"}
                }
                row(class = "radio-pair") {
                    RadioGroupItem(value = "express", label = "Express")
                    text {"Express"}
                }
                row(class = "radio-pair") {
                    RadioGroupItem(value = "drone", label = "Drone", disabled = true)
                    text(class = "radio-note") {"Drone — coming soon"}
                }
            }
            // The whole group disabled.
            RadioGroup(default_value = "eu", label = "Data region", disabled = true) {
                row(class = "radio-pair") {
                    RadioGroupItem(value = "eu", label = "Europe")
                    text {"Europe"}
                }
                row(class = "radio-pair") {
                    RadioGroupItem(value = "us", label = "United States")
                    text {"United States"}
                }
            }
            // Invalid until something is chosen.
            column(class = "doc-stack") {
                RadioGroup(value = size, label = "Size") {
                    row(class = "radio-pair") {
                        RadioGroupItem(value = "s", label = "Small", invalid = missing)
                        text {"Small"}
                    }
                    row(class = "radio-pair") {
                        RadioGroupItem(value = "m", label = "Medium", invalid = missing)
                        text {"Medium"}
                    }
                }
                if move || missing.get() {
                    text(class = "radio-error") {"Choose a size."}
                } else {}
            }
        }
    }
}
