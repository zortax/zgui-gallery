use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("demo.css");

#[component]
pub fn TextareaDemo() -> impl IntoView {
    install_stylesheet("example-textarea-demo", CSS);
    let name = NodeRef::new();
    let area = NodeRef::new();

    view! {
        column(class = "textarea-demo") {
            Label(node_ref = name, control = area) {"Your message"}
            Textarea(
                node_ref = area,
                labelled_by = name,
                placeholder = "Tell us what you think of the new release…"
            )
            text(class = "textarea-demo__hint") {"Your message will be copied to the support team."}
        }
    }
}
