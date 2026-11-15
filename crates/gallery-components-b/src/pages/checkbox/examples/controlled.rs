use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("state.css");

#[component]
pub fn CheckboxControlled() -> impl IntoView {
    install_stylesheet("example-checkbox-state", CSS);
    // The parent keeps a plain bool. Binding::controlled maps it to Checked and back.
    let backups = RwSignal::new_local(true);
    let confirm = RwSignal::new_local(false);
    let binding = Binding::controlled(
        Signal::derive_local(move || Checked::from(backups.get())),
        move |next: Checked| {
            if next.is_checked() {
                backups.set(true);
                confirm.set(false);
            } else {
                // Turning backups off needs a second press on the confirmation below.
                confirm.set(true);
            }
        },
    );

    view! {
        column(class = "doc-stack") {
            row(class = "checkbox-state") {
                Checkbox(checked = binding, a11y:label = "Nightly backups")
                text {"Nightly backups"}
            }
            if move || confirm.get() {
                row(class = "checkbox-state") {
                    text {"Stop backing up this project?"}
                    Button(
                        variant = ButtonVariant::Destructive,
                        size = ButtonSize::Xs,
                        on:click = move |_| {
                            backups.set(false);
                            confirm.set(false);
                        }
                    ) {"Turn off"}
                    Button(
                        variant = ButtonVariant::Ghost,
                        size = ButtonSize::Xs,
                        on:click = move |_| confirm.set(false)
                    ) {"Keep"}
                }
            } else {}
            row(class = "checkbox-state") {
                text {"backups"}
                text(class = "checkbox-state__value") {{move || backups.get().to_string()}}
            }
        }
    }
}
