use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn InputDisabled() -> impl IntoView {
    let name = NodeRef::new();
    let field = NodeRef::new();

    view! {
        column(class = "doc-stack") {
            Label(node_ref = name, control = field) {"Workspace URL"}
            Input(
                node_ref = field,
                labelled_by = name,
                default_value = "acme.zgui.app",
                disabled = true
            )
        }
    }
}
