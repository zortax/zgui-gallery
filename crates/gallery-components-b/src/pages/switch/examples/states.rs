use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("cells.css");

#[component]
pub fn SwitchStates() -> impl IntoView {
    install_stylesheet("example-switch-cells", CSS);

    view! {
        row(class = "switch-cells") {
            column(class = "switch-cell") {
                Switch(a11y:label = "Off")
                text {"Off"}
            }
            column(class = "switch-cell") {
                Switch(default_checked = true, a11y:label = "On")
                text {"On"}
            }
            column(class = "switch-cell") {
                Switch(disabled = true, a11y:label = "Disabled, off")
                text {"Disabled"}
            }
            column(class = "switch-cell") {
                Switch(default_checked = true, disabled = true, a11y:label = "Disabled, on")
                text {"Disabled, on"}
            }
        }
    }
}
