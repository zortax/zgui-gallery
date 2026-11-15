use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("field.css");

#[component]
pub fn SwitchField() -> impl IntoView {
    install_stylesheet("example-switch-field", CSS);

    view! {
        column(class = "switch-fields") {
            Field(orientation = FieldOrientation::Horizontal, class = "switch-field") {
                FieldContent {
                    FieldTitle {"Share usage data"}
                    FieldDescription {"Anonymous crash reports and feature usage help us fix bugs."}
                }
                Switch(default_checked = true, a11y:label = "Share usage data")
            }
            Field(orientation = FieldOrientation::Horizontal, class = "switch-field") {
                FieldContent {
                    FieldTitle {"Beta features"}
                    FieldDescription {"Try new components before they are released."}
                }
                Switch(a11y:label = "Beta features")
            }
        }
    }
}
