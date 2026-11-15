use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn FieldDisabled() -> impl IntoView {
    view! {
        // disabled on the Field fades its label and text; disable the control as well.
        Field(disabled = true) {
            FieldLabel {"Organisation"}
            Input(label = "Organisation", default_value = "Analytical Engines Ltd", disabled = true)
            FieldDescription {"Only an owner can rename the organisation."}
        }
    }
}
