use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("label.css");

#[component]
pub fn LabelWithInput() -> impl IntoView {
    install_stylesheet("example-label", CSS);
    let email = NodeRef::new();
    let email_label = NodeRef::new();

    view! {
        column(class = "label-field") {
            Label(node_ref = email_label, control = email) {"Email"}
            Input(node_ref = email, labelled_by = email_label, placeholder = "you@example.com")
            text(class = "label-hint") {"Press the label: focus moves to the field."}
        }
    }
}
