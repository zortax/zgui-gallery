use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("cells.css");

#[component]
pub fn SwitchSizes() -> impl IntoView {
    install_stylesheet("example-switch-cells", CSS);

    view! {
        row(class = "switch-cells") {
            column(class = "switch-cell") {
                Switch(size = SwitchSize::Sm, default_checked = true, a11y:label = "Small")
                text {"Sm"}
            }
            column(class = "switch-cell") {
                Switch(default_checked = true, a11y:label = "Medium")
                text {"Md"}
            }
        }
    }
}
