use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("label.css");

#[component]
pub fn InputWithLabel() -> impl IntoView {
    install_stylesheet("example-input-label", CSS);
    let first_label = NodeRef::new();
    let first = NodeRef::new();
    let last_label = NodeRef::new();
    let last = NodeRef::new();

    view! {
        column(class = "input-labels") {
            column(class = "input-labels__field") {
                // `control` lets a press on the label focus the field; `labelled_by` names the
                // field after the label for assistive technology.
                Label(node_ref = first_label, control = first) {"First name"}
                Input(node_ref = first, labelled_by = first_label, placeholder = "Ada")
            }
            column(class = "input-labels__field") {
                Label(node_ref = last_label, control = last) {"Last name"}
                Input(node_ref = last, labelled_by = last_label, placeholder = "Lovelace")
            }
            // Without a visible label, name the field with `label`.
            Input(label = "Search documentation", placeholder = "Search documentation…")
        }
    }
}
