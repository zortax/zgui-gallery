use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("demo.css");

#[component]
pub fn RadioGroupDemo() -> impl IntoView {
    install_stylesheet("example-radio-group-demo", CSS);
    let notify = RwSignal::new_local(String::from("mentions"));

    view! {
        column(class = "radio-demo") {
            text(class = "radio-demo__title") {"Notify me about…"}
            RadioGroup(value = notify, label = "Notify me about") {
                Choice(value = "all", text = "All new messages")
                Choice(value = "mentions", text = "Direct messages and mentions")
                Choice(value = "none", text = "Nothing")
            }
        }
    }
}

/// One radio with a label that names it and focuses it when pressed.
#[component]
fn Choice(value: &'static str, text: &'static str) -> impl IntoView {
    let name = NodeRef::new();
    let item = NodeRef::new();
    view! {
        row(class = "radio-demo__choice") {
            RadioGroupItem(value = value, node_ref = item, labelled_by = name)
            Label(node_ref = name, control = item) {{text}}
        }
    }
}
