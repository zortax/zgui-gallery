use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn FieldInvalid() -> impl IntoView {
    let email = RwSignal::new_local(String::from("ada@example"));
    let error = Signal::derive_local(move || email.with(|text| problem(text)));
    let invalid = Signal::derive_local(move || error.get().is_some());

    view! {
        // invalid on the Field colours the label; on the control it draws the red border.
        Field(invalid = invalid) {
            FieldLabel {"Email"}
            Input(label = "Email", value = email, invalid = invalid)
            if move || invalid.get() {
                FieldError {{move || error.get().unwrap_or_default()}}
            } else {
                FieldDescription {"We'll never share your email."}
            }
        }
    }
}

/// What is wrong with an address, if anything.
fn problem(text: &str) -> Option<&'static str> {
    let domain = text.split_once('@').map(|(_, domain)| domain);
    if text.is_empty() {
        Some("An email address is required.")
    } else if !domain.is_some_and(|domain| domain.contains('.')) {
        Some("Enter an address like name@example.com.")
    } else {
        None
    }
}
