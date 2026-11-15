use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("label.css");

#[component]
pub fn CheckboxLabel() -> impl IntoView {
    install_stylesheet("example-checkbox-label", CSS);
    let remember_name = NodeRef::new();
    let remember_box = NodeRef::new();
    let updates = RwSignal::new_local(Checked::Yes);
    let updates_name = NodeRef::new();
    let updates_box = NodeRef::new();

    view! {
        column(class = "checkbox-label") {
            row(class = "checkbox-label__row") {
                // labelled_by names the box; control makes pressing the label focus it.
                Checkbox(node_ref = remember_box, labelled_by = remember_name)
                Label(node_ref = remember_name, control = remember_box) {
                    "Remember this device for 30 days"
                }
            }
            row(class = "checkbox-label__row") {
                Checkbox(node_ref = updates_box, checked = updates, labelled_by = updates_name)
                // A label only focuses its control. To toggle on a press too, listen for it.
                Label(
                    node_ref = updates_name,
                    control = updates_box,
                    on:click = move |_| updates.update(|c| *c = c.toggled())
                ) {
                    "Email me about product updates"
                }
            }
        }
    }
}
