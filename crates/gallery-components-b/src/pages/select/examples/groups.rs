use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("widths.css");

#[component]
pub fn SelectGroups() -> impl IntoView {
    install_stylesheet("example-select-widths", CSS);

    view! {
        Select {
            SelectTrigger(label = "Server region", class = "select-w") {
                SelectValue(placeholder = "Select a region")
            }
            SelectContent {
                SelectGroup(label = "Europe") {
                    SelectLabel {"Europe"}
                    SelectItem(value = "fra") {"Frankfurt"}
                    SelectItem(value = "ams") {"Amsterdam"}
                    SelectItem(value = "hel") {"Helsinki"}
                }
                SelectSeparator()
                SelectGroup(label = "North America") {
                    SelectLabel {"North America"}
                    SelectItem(value = "iad") {"Virginia"}
                    SelectItem(value = "sfo") {"San Francisco"}
                }
                SelectSeparator()
                SelectGroup(label = "Asia Pacific") {
                    SelectLabel {"Asia Pacific"}
                    SelectItem(value = "nrt") {"Tokyo"}
                    SelectItem(value = "syd") {"Sydney"}
                }
            }
        }
    }
}
