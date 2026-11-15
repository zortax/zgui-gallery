use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn LabelsAndRelations() -> impl IntoView {
    install_stylesheet("example-a11y-labels", include_str!("labels.css"));
    let name = RwSignal::new_local(String::from("Al"));
    let field = NodeRef::new();
    let hint = NodeRef::new();
    let error = NodeRef::new();
    let invalid =
        Signal::derive_local(move || name.with(|n| !n.is_empty() && n.chars().count() < 3));

    view! {
        column(class = "labels") {
            column(class = "labels__field") {
                // Pressing the label focuses the input; the input takes its name from it.
                Label(control = field) {"Display name"}
                Input(
                    value = name,
                    node_ref = field,
                    invalid = invalid,
                    placeholder = "Ada Lovelace",
                    // A relation that follows state: the hint, or the error once there is one.
                    a11y:described_by = move || Some(if invalid.get() { error } else { hint })
                )
                if move || invalid.get() {
                    text(class = "labels__error", node_ref = error) {
                        "Use at least three characters."
                    }
                } else {
                    text(class = "labels__hint", node_ref = hint) {
                        "Shown on your profile and in comments."
                    }
                }
            }
            row(class = "labels__toolbar") {
                // An icon carries no words, so an icon-only button needs a label of its own.
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Icon,
                    a11y:label = "Bold"
                ) {
                    Lucide(icon = lucide::BOLD)
                }
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Icon,
                    a11y:label = "Italic"
                ) {
                    Lucide(icon = lucide::ITALIC)
                }
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Icon,
                    a11y:label = "Insert link",
                    a11y:keyboard_shortcut = "Ctrl+K"
                ) {
                    Lucide(icon = lucide::LINK)
                }
            }
        }
    }
}
