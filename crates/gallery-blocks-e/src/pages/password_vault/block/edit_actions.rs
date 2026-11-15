use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::vault::Vault;

/// Edit, or Cancel and Save while editing.
///
/// The two sets share one grid cell and only the current one is visible, so the slot is
/// always as wide as Cancel and Save together and nothing beside it moves.
#[component]
pub fn EditActions(vault: Vault) -> impl IntoView {
    let none = Signal::derive_local(move || vault.selected.get().is_none());
    let state = move || {
        Some(
            if vault.editing.get() {
                "editing"
            } else {
                "viewing"
            }
            .to_owned(),
        )
    };

    view! {
        box(class = "vault-edit", attr:data-state = state) {
            row(class = "vault-edit__set vault-edit__set--view") {
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Sm,
                    disabled = none,
                    class = "vault-edit__edit",
                    a11y:keyboard_shortcut = "Ctrl+E",
                    on:click = move |_| vault.begin_edit()
                ) {
                    Lucide(icon = lucide::PENCIL)
                    "Edit"
                }
            }
            row(class = "vault-edit__set vault-edit__set--edit") {
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::Sm,
                    class = "vault-edit__cancel",
                    on:click = move |_| vault.cancel_edit()
                ) {
                    "Cancel"
                }
                Button(
                    size = ButtonSize::Sm,
                    class = "vault-edit__save",
                    a11y:keyboard_shortcut = "Ctrl+S",
                    on:click = move |_| vault.save()
                ) {
                    Lucide(icon = lucide::CHECK)
                    "Save"
                }
            }
        }
    }
}
