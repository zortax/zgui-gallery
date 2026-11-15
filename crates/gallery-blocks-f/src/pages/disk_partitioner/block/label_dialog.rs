use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::hint_line::HintLineProps;
use super::partitioner::Partitioner;

/// Label: the file system's name, checked against how long a label it can hold.
#[component]
pub fn LabelDialog(parts: Partitioner) -> impl IntoView {
    let d = parts.drafts;
    let problem = Signal::derive_local(move || parts.rename_problem());
    let blocked = Signal::derive_local(move || problem.with(Option::is_some));
    let hint = Signal::derive_local(move || {
        let fs = parts.label_fs();
        format!(
            "A {} label holds up to {} characters. Leave it empty to clear it.",
            fs.name(),
            fs.label_max()
        )
    });
    let title = move || {
        d.target
            .get()
            .and_then(|id| parts.part(id))
            .map_or(String::new(), |p| {
                format!("Label /dev/{}", Partitioner::name_of(&p))
            })
    };
    let field = NodeRef::new();

    view! {
        Dialog(open = d.label_open) {
            DialogContent(class = "dpart-dialog dpart-label") {
                DialogHeader {
                    DialogTitle {{title}}
                    DialogDescription {"The label is how file managers and /etc/fstab can find the file system."}
                }
                column(class = "dpart-form") {
                    column(class = "dpart-field") {
                        Label(control = field, class = "dpart-field__label") {"Label"}
                        Input(node_ref = field, value = d.rename, invalid = blocked, class = "dpart-label__input")
                    }
                    HintLine(hint = hint, problem = problem)
                }
                DialogFooter {
                    DialogClose(variant = ButtonVariant::Outline) {"Cancel"}
                    Button(
                        class = "dpart-label__save",
                        disabled = blocked,
                        on:click = move |_| parts.confirm_label()
                    ) {"Set label"}
                }
            }
        }
    }
}
