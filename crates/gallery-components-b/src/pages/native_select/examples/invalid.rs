use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("invalid.css");

#[component]
pub fn NativeSelectInvalid() -> impl IntoView {
    install_stylesheet("example-native-select-invalid", CSS);
    let name = NodeRef::new();
    let field = NodeRef::new();
    let reason = RwSignal::new_local(String::new());
    let missing = Signal::derive_local(move || reason.with(String::is_empty));

    view! {
        column(class = "ns-invalid") {
            Label(node_ref = name, control = field) {"Reason for cancelling"}
            NativeSelect(
                node_ref = field,
                value = reason,
                placeholder = "Choose a reason…",
                invalid = missing,
                a11y:labelled_by = name
            ) {
                NativeSelectOption(value = "price") {"It's too expensive"}
                NativeSelectOption(value = "features") {"Missing features I need"}
                NativeSelectOption(value = "switching") {"Switching to another product"}
                NativeSelectOption(value = "other") {"Something else"}
            }
            if move || missing.get() {
                text(class = "ns-invalid__error") {"Choose a reason to continue."}
            } else {
                text(class = "ns-invalid__ok") {"Thanks — this helps us improve."}
            }
        }
    }
}
