use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("states.css");

#[component]
pub fn TextareaInvalid() -> impl IntoView {
    install_stylesheet("example-textarea-states", CSS);
    let name = NodeRef::new();
    let area = NodeRef::new();
    let report = RwSignal::new_local(String::from("It crashed."));
    let count = move || report.with(|text| text.trim().chars().count());
    let short = Signal::derive_local(move || count() < 30);

    view! {
        column(class = "textarea-field") {
            Label(node_ref = name, control = area) {"Steps to reproduce"}
            Textarea(node_ref = area, labelled_by = name, value = report, invalid = short)
            if move || short.get() {
                text(class = "textarea-error") {
                    {move || format!("Add a little more detail ({}/30 characters).", count())}
                }
            } else {
                text(class = "textarea-note") {"Thanks — that is enough to go on."}
            }
        }
    }
}
