use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn FieldTextarea() -> impl IntoView {
    view! {
        Field {
            FieldLabel {"Feedback"}
            Textarea(label = "Feedback", placeholder = "Your feedback helps us improve…")
            FieldDescription {"Share your thoughts about the new navigation."}
        }
    }
}
