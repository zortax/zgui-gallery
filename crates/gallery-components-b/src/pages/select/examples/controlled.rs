use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("state.css");

#[component]
pub fn SelectControlled() -> impl IntoView {
    install_stylesheet("example-select-state", CSS);
    let target = RwSignal::new_local(String::from("staging"));
    let unlocked = RwSignal::new_local(Checked::No);
    let refused = RwSignal::new_local(false);
    let unlock_label = NodeRef::new();
    let unlock_box = NodeRef::new();

    // The parent decides: production can only be chosen once the box is ticked.
    let binding = Binding::controlled(target, move |next: String| {
        let allowed = next != "production" || unlocked.get_untracked().is_checked();
        refused.set(!allowed);
        if allowed {
            target.set(next);
        }
    });

    view! {
        column(class = "doc-stack") {
            Select(value = binding) {
                SelectTrigger(label = "Deploy target") {
                    SelectValue()
                }
                SelectContent {
                    SelectItem(value = "preview") {"Preview"}
                    SelectItem(value = "staging") {"Staging"}
                    SelectItem(value = "production") {"Production"}
                }
            }
            row(class = "select-state") {
                Checkbox(node_ref = unlock_box, checked = unlocked, labelled_by = unlock_label)
                Label(node_ref = unlock_label, control = unlock_box) {"Allow production deploys"}
            }
            row(class = "select-state") {
                text {"target"}
                text(class = "select-state__value") {{move || target.get()}}
                if move || refused.get() {
                    text {"Production is locked. Tick the box first."}
                } else {}
            }
        }
    }
}
