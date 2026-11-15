use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::edit_actions::EditActionsProps;
use super::vault::Vault;

/// Where the item lives, the favourite switch and the edit buttons.
///
/// Every control is here whether an item is selected or not; with none they are disabled.
#[component]
pub fn DetailToolbar(vault: Vault) -> impl IntoView {
    let place = move || {
        vault.current().map_or_else(
            || ("—".to_owned(), String::new()),
            |item| {
                (
                    item.vault().name().to_owned(),
                    item.category().one().to_owned(),
                )
            },
        )
    };
    let vault_icon = Signal::derive_local(move || {
        vault
            .current()
            .map_or(lucide::LOCK, |item| item.vault().icon())
    });
    let none = Signal::derive_local(move || vault.selected.get().is_none());
    let favourite = move || vault.current().is_some_and(|item| item.favourite);
    let toggle = move |_: &mut EventCx<'_, events::Click>| {
        if let Some(index) = vault.selected.get_untracked() {
            vault.toggle_favourite(index);
        }
    };

    view! {
        row(class = "vault-detail__toolbar") {
            row(class = "vault-detail__place") {
                Lucide(icon = vault_icon, size = IconSize::Sm)
                text(class = "vault-detail__vault") {{move || place().0}}
                Lucide(icon = lucide::CHEVRON_RIGHT, size = IconSize::Sm, class = "vault-detail__sep")
                text(class = "vault-detail__category") {{move || place().1}}
            }
            spacer()
            Button(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::IconSm,
                disabled = none,
                class = "vault-detail__favourite",
                attr:data-on = move || favourite().then(|| "true".to_owned()),
                a11y:label = "Favourite",
                a11y:toggled_on = move || favourite(),
                on:click = toggle
            ) {
                Lucide(icon = lucide::STAR)
            }
            EditActions(vault = vault)
        }
    }
}
