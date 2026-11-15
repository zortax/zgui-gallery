use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn DialogDismissal() -> impl IntoView {
    let outside = RwSignal::new_local(false);
    let escape = RwSignal::new_local(true);
    let outside_switch = NodeRef::new();
    let escape_switch = NodeRef::new();

    view! {
        column(class = "doc-stack") {
            row(class = "doc-row") {
                Switch(checked = outside, node_ref = outside_switch)
                Label(control = outside_switch) {"Close on outside press"}
            }
            row(class = "doc-row") {
                Switch(checked = escape, node_ref = escape_switch)
                Label(control = escape_switch) {"Close on Escape"}
            }
            Dialog {
                DialogTrigger(
                    variant = ButtonVariant::Outline,
                    class = "dialog-dismissal-trigger"
                ) {
                    "Review terms"
                }
                DialogContent(
                    dismiss_on_outside_press = outside,
                    dismiss_on_escape = escape,
                    dismiss_control = false
                ) {
                    DialogHeader {
                        DialogTitle {"Updated terms of service"}
                        DialogDescription {
                            "We changed how we store uploaded files. Read the summary and accept \
                             to keep using your workspace."
                        }
                    }
                    DialogFooter {
                        DialogClose(variant = ButtonVariant::Outline) {"Decline"}
                        DialogClose(variant = ButtonVariant::Default) {"Accept"}
                    }
                }
            }
        }
    }
}
