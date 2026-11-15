use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("required.css");

#[component]
pub fn InputRequired() -> impl IntoView {
    install_stylesheet("example-input-required", CSS);
    let name = NodeRef::new();
    let field = NodeRef::new();

    view! {
        column(class = "doc-stack") {
            Label(node_ref = name, control = field) {
                "Company name"
                text(class = "input-required__mark") {"*"}
            }
            // `required` is announced to assistive technology; the asterisk is for the eye.
            Input(node_ref = field, labelled_by = name, required = true, placeholder = "Acme Inc.")
        }
    }
}
