use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("demo.css");

#[component]
pub fn CheckboxDemo() -> impl IntoView {
    install_stylesheet("example-checkbox-demo", CSS);
    let accepted = RwSignal::new_local(Checked::No);
    let name = NodeRef::new();
    let control = NodeRef::new();

    view! {
        column(class = "checkbox-demo") {
            row(class = "checkbox-demo__row") {
                Checkbox(
                    node_ref = control,
                    checked = accepted,
                    labelled_by = name,
                    class = "shot-checkbox-demo" // gallery:hide
                )
                column(class = "checkbox-demo__text") {
                    Label(node_ref = name, control = control) {"Accept terms and conditions"}
                    text(class = "checkbox-demo__hint") {
                        "You agree to our Terms of Service and Privacy Policy."
                    }
                }
            }
            Button(disabled = Signal::derive_local(move || !accepted.get().is_checked())) {
                "Create account"
            }
        }
    }
}
