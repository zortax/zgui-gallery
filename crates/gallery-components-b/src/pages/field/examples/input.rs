use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn FieldInput() -> impl IntoView {
    view! {
        FieldGroup {
            Field {
                FieldLabel {"Username"}
                Input(label = "Username", placeholder = "ada")
                FieldDescription {"Choose a unique username for your account."}
            }
            Field {
                FieldLabel {"Password"}
                FieldDescription {"Must be at least 12 characters long."}
                Input(label = "Password", placeholder = "••••••••••••")
            }
        }
    }
}
