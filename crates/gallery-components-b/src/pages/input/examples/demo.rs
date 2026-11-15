use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("demo.css");

#[component]
pub fn InputDemo() -> impl IntoView {
    install_stylesheet("example-input-demo", CSS);
    let name = NodeRef::new();
    let field = NodeRef::new();

    view! {
        column(class = "input-demo") {
            Label(node_ref = name, control = field) {"Email"}
            Input(node_ref = field, labelled_by = name, placeholder = "you@example.com")
            text(class = "input-demo__hint") {"We'll send a sign-in link to this address."}
        }
    }
}
