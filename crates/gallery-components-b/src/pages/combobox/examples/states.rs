use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("pair.css");

#[component]
pub fn ComboboxStates() -> impl IntoView {
    install_stylesheet("example-combobox-pair", CSS);

    view! {
        row(class = "combobox-pair") {
            Combobox {
                ComboboxInput(placeholder = "Pick a seat…", label = "Seat")
                ComboboxContent {
                    ComboboxItem(value = "12a", text = "12A window") {"12A · window"}
                    // Disabled items are shown but skipped by the arrow keys.
                    ComboboxItem(value = "12b", text = "12B middle", disabled = true) {
                        "12B · middle — taken"
                    }
                    ComboboxItem(value = "12c", text = "12C aisle") {"12C · aisle"}
                    ComboboxItem(value = "14a", text = "14A window", disabled = true) {
                        "14A · window — taken"
                    }
                    ComboboxItem(value = "14c", text = "14C aisle") {"14C · aisle"}
                }
            }
            Combobox {
                ComboboxInput(placeholder = "Check-in closed", label = "Seat", disabled = true)
                ComboboxContent {
                    ComboboxItem(value = "12a") {"12A"}
                }
            }
        }
    }
}
