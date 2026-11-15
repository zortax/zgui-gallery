use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::ACCOUNT;
use super::generator_popover::GeneratorPopoverProps;
use super::vault::{Nav, Vault};

/// The app's name, the search over every item, the generator and the lock.
#[component]
pub fn HeaderBar(vault: Vault) -> impl IntoView {
    // The field writes through `search`, which narrows the list straight away. Searching
    // while Watchtower shows goes back to the items, where the results are.
    let query = Binding::controlled(
        Signal::derive_local(move || vault.query.get()),
        move |text: String| {
            vault.search(text);
            if vault.nav.get_untracked() == Nav::Watchtower {
                vault.navigate(Nav::All);
            }
        },
    );
    let empty = Signal::derive_local(move || vault.query.with(String::is_empty));
    let placeholder = vault
        .items
        .with_untracked(|items| format!("Search {} items", items.len()));

    view! {
        row(class = "vault-header") {
            row(class = "vault-header__brand") {
                box(class = "vault-header__logo") { Lucide(icon = lucide::KEY_SQUARE) }
                column(class = "vault-header__titles") {
                    text(class = "vault-header__name") {"Keyvale"}
                    text(class = "vault-header__account") {{ACCOUNT}}
                }
            }
            InputGroup(class = "vault-header__search") {
                InputGroupAddon { Lucide(icon = lucide::SEARCH) }
                InputGroupInput(value = query, placeholder = placeholder, a11y:label = "Search items")
                // Always there, so the field never changes width; disabled while empty.
                InputGroupAddon(align = InputGroupAddonAlign::InlineEnd) {
                    InputGroupButton(
                        size = InputGroupButtonSize::IconXs,
                        disabled = empty,
                        class = "vault-header__clear",
                        a11y:label = "Clear search",
                        on:click = move |_| vault.search(String::new())
                    ) {
                        Lucide(icon = lucide::X)
                    }
                }
            }
            spacer()
            GeneratorPopover(vault = vault, compact = false)
            Button(
                variant = ButtonVariant::Outline,
                size = ButtonSize::Sm,
                class = "vault-header__lock",
                a11y:keyboard_shortcut = "Ctrl+L",
                on:click = move |_| vault.lock()
            ) {
                Lucide(icon = lucide::LOCK)
                "Lock"
                Kbd(class = "vault-header__kbd") {"Ctrl L"}
            }
        }
    }
}
