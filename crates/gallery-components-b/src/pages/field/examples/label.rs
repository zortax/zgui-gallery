use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn FieldWithLabel() -> impl IntoView {
    let name = NodeRef::new();
    let field = NodeRef::new();

    view! {
        Field {
            // A Label related both ways: pressing it focuses the field,
            // and the field is announced by its text.
            Label(node_ref = name, control = field) {"Display name"}
            Input(node_ref = field, labelled_by = name, default_value = "Ada Lovelace")
            FieldDescription {"Press the label: the field takes focus."}
        }
    }
}
