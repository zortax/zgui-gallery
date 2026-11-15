use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("states.css");

#[component]
pub fn TextareaDisabled() -> impl IntoView {
    install_stylesheet("example-textarea-states", CSS);
    let name = NodeRef::new();
    let area = NodeRef::new();

    view! {
        column(class = "textarea-field") {
            Label(node_ref = name, control = area) {"Reply"}
            Textarea(
                node_ref = area,
                labelled_by = name,
                placeholder = "This conversation has been locked.",
                disabled = true
            )
        }
    }
}
