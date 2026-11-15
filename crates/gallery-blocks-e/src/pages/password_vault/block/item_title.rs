use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::letter_tile::LetterTileProps;
use super::vault::Vault;

/// The item's tile, title and kind. In edit mode the title becomes a field in the same box.
#[component]
pub fn ItemTitle(vault: Vault, index: usize) -> impl IntoView {
    let spec = vault.with_item(index, |item| item.spec());
    let title = move || vault.with_item(index, |item| item.title.clone());
    let draft = Binding::controlled(
        Signal::derive_local(move || vault.draft.with(|d| d.title.clone())),
        move |text: String| vault.edit_title(text),
    );
    let kind = format!("{} · {} vault", spec.category.one(), spec.vault.name());

    view! {
        row(class = "vault-item__head") {
            LetterTile(vault = vault, index = index, large = true)
            column(class = "vault-item__titles") {
                // The text and the field share one cell of a fixed height.
                box(class = "vault-item__title-slot") {
                    text(class = "vault-item__title") {{move || title()}}
                    if move || vault.editing.get() {
                        Input(value = draft, class = "vault-input vault-input--title", label = "Title")
                    } else {}
                }
                text(class = "vault-item__kind") {{kind}}
            }
        }
    }
}
