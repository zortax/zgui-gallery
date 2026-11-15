use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::UnsyncCallback;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::{Category, FieldKind};
use super::item::Item;
use super::totp;
use super::vault::{Copied, Surface, Vault};

/// The context menu of the item list.
///
/// One menu serves every row. A secondary press on a row selects it before the menu opens, so
/// the menu acts on the selected item. Actions an item has no field for stay in the menu,
/// disabled, so the menu has the same shape for every item.
#[component]
pub fn ItemMenu(vault: Vault, children: Children) -> impl IntoView {
    // The menu's content is rebuilt each time it opens, so what it captures must be `Copy`.
    let lacks = move |kind: FieldKind| {
        Signal::derive_local(move || {
            vault
                .current()
                .is_none_or(|item| item.field(kind).is_none())
        })
    };
    // Only a login has a username; a card's first text field is its holder.
    let no_username = Signal::derive_local(move || {
        vault
            .current()
            .is_none_or(|item| item.category() != Category::Login)
    });
    let favourite = move || vault.current().is_some_and(|item| item.favourite);
    let none = Signal::derive_local(move || vault.selected.get().is_none());

    view! {
        ContextMenu(open = vault.surface_open(Surface::ItemMenu)) {
            ContextMenuTrigger(class = "vault-list__menu-area") {{children.into_view_once()}}
            ContextMenuContent(
                class = "vault-menu",
                on:pointer_down = move |_| vault.touch(),
                on:key_down = move |ev| vault.surface_key(ev)
            ) {
                MenuItem(disabled = no_username, on_select = copy(vault, FieldKind::Text)) {
                    Lucide(icon = lucide::USER)
                    "Copy username"
                }
                MenuItem(disabled = lacks(FieldKind::Password), on_select = copy(vault, FieldKind::Password)) {
                    Lucide(icon = lucide::KEY_ROUND)
                    "Copy password"
                }
                MenuItem(disabled = lacks(FieldKind::Totp), on_select = copy(vault, FieldKind::Totp)) {
                    Lucide(icon = lucide::TIMER)
                    "Copy one-time password"
                }
                MenuSeparator()
                MenuItem(
                    disabled = none,
                    on_select = on_selected(vault, move |index| vault.toggle_favourite(index))
                ) {
                    Lucide(icon = lucide::STAR)
                    text {{move || if favourite() { "Remove from Favourites" } else { "Add to Favourites" }}}
                }
                MenuItem(disabled = none, shortcut = "Ctrl+E", on_select = on_selected(vault, move |_| vault.begin_edit())) {
                    Lucide(icon = lucide::PENCIL)
                    "Edit"
                }
            }
        }
    }
}

/// A menu action on the selected item.
fn on_selected(vault: Vault, act: impl Fn(usize) + 'static) -> UnsyncCallback<()> {
    UnsyncCallback::new(move |()| {
        if let Some(index) = vault.selected.get_untracked() {
            act(index);
        }
    })
}

/// Copies the selected item's first field of a kind; a one-time password as its current code.
fn copy(vault: Vault, kind: FieldKind) -> UnsyncCallback<()> {
    on_selected(vault, move |index| {
        let found = vault.items.with_untracked(|items| {
            let item: &Item = &items[index];
            let field = item.field(kind)?;
            Some((field, item.values[field].clone()))
        });
        if let Some((field, value)) = found {
            let text = if kind == FieldKind::Totp {
                totp::code(&value, vault.now.get_untracked()).replace(' ', "")
            } else {
                value
            };
            vault.copy(Copied::Field(index, field), text);
        }
    })
}
