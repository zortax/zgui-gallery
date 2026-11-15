use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("states.css");

#[component]
pub fn CheckboxStates() -> impl IntoView {
    install_stylesheet("example-checkbox-states", CSS);

    view! {
        row(class = "checkbox-states") {
            column(class = "checkbox-states__cell") {
                Checkbox(a11y:label = "Unchecked")
                text {"Unchecked"}
            }
            column(class = "checkbox-states__cell") {
                Checkbox(default_checked = Checked::Yes, a11y:label = "Checked")
                text {"Checked"}
            }
            column(class = "checkbox-states__cell") {
                Checkbox(default_checked = Checked::Mixed, a11y:label = "Mixed")
                text {"Mixed"}
            }
            column(class = "checkbox-states__cell") {
                Checkbox(disabled = true, a11y:label = "Disabled")
                text {"Disabled"}
            }
            column(class = "checkbox-states__cell") {
                Checkbox(default_checked = Checked::Yes, disabled = true, a11y:label = "Locked")
                text {"Disabled, checked"}
            }
            column(class = "checkbox-states__cell") {
                Checkbox(invalid = true, a11y:label = "Invalid")
                text {"Invalid"}
            }
        }
    }
}
