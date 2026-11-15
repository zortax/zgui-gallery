use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("label.css");

#[component]
pub fn LabelDemo() -> impl IntoView {
    install_stylesheet("example-label", CSS);
    // The label points at the control it focuses; the control points at the label that names it.
    let terms = NodeRef::new();
    let terms_label = NodeRef::new();

    view! {
        row(class = "label-row") {
            Checkbox(node_ref = terms, labelled_by = terms_label)
            Label(node_ref = terms_label, control = terms) {"Accept terms and conditions"}
        }
    }
}
