use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn FieldHorizontal() -> impl IntoView {
    view! {
        FieldGroup {
            Field(orientation = FieldOrientation::Horizontal) {
                Switch(default_checked = true, a11y:label = "Marketing emails")
                FieldContent {
                    FieldTitle {"Marketing emails"}
                    FieldDescription {"Receive emails about new products, features and more."}
                }
            }
            Field(orientation = FieldOrientation::Horizontal) {
                Checkbox(default_checked = Checked::Yes, a11y:label = "Security alerts")
                FieldContent {
                    FieldTitle {"Security alerts"}
                    FieldDescription {"Get notified when someone signs in from a new device."}
                }
            }
            Field(orientation = FieldOrientation::Horizontal) {
                FieldContent {
                    FieldTitle {"Two-factor authentication"}
                    FieldDescription {"Require a code from your authenticator app at sign-in."}
                }
                Button(variant = ButtonVariant::Outline, size = ButtonSize::Sm) {"Set up"}
            }
        }
    }
}
