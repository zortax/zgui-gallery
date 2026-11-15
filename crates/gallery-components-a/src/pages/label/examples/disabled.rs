use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("label.css");

#[component]
pub fn LabelDisabled() -> impl IntoView {
    install_stylesheet("example-label", CSS);
    let locked = RwSignal::new_local(true);
    let (field, field_label) = (NodeRef::new(), NodeRef::new());
    let (lock, lock_label) = (NodeRef::new(), NodeRef::new());

    view! {
        column(class = "label-fields") {
            row(class = "label-row") {
                Switch(checked = locked, node_ref = lock, labelled_by = lock_label)
                Label(node_ref = lock_label, control = lock) {"Lock the workspace name"}
            }
            column(class = "label-field") {
                // `data-disabled` fades the label with its control.
                Label(
                    node_ref = field_label,
                    control = field,
                    attr:data-disabled = move || locked.get().then(|| "true".to_owned())
                ) {
                    "Workspace name"
                }
                Input(
                    node_ref = field,
                    labelled_by = field_label,
                    default_value = "acme-production",
                    disabled = locked
                )
            }
        }
    }
}
