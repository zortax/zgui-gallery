use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("states.css");

const NOTES: &str = "v0.4.2 — 14 October\n\
• Calendar ranges can span two months.\n\
• Select keeps its highlight when reopened.\n\
• Fixed a caret flicker in read-only fields.";

#[component]
pub fn TextareaReadOnly() -> impl IntoView {
    install_stylesheet("example-textarea-states", CSS);
    let name = NodeRef::new();
    let area = NodeRef::new();

    view! {
        column(class = "textarea-field") {
            Label(node_ref = name, control = area) {"Release notes"}
            Textarea(node_ref = area, labelled_by = name, default_value = NOTES, read_only = true)
            text(class = "textarea-note") {"Select and copy any part of the notes."}
        }
    }
}
