use gallery_kit::icons::lucide;
use zgui::prelude::*;
use zgui::{component, view};

use super::data::{Category, TAGS, VaultId};
use super::nav_item::NavItemProps;
use super::vault::{Nav, Vault};

/// Every place the sidebar can go, in the order it lists them.
fn places() -> Vec<Nav> {
    let mut places = vec![Nav::All, Nav::Favourites, Nav::Watchtower];
    places.extend(VaultId::ALL.map(Nav::Vault));
    places.extend(Category::ALL.map(Nav::Category));
    places.extend(TAGS.map(Nav::Tag));
    places
}

/// The vaults, the categories, the tags and Watchtower.
///
/// The sidebar is one tab stop: the selected place takes the focus, and the arrow keys move
/// the selection (and the focus with it) up and down the list.
#[component]
pub fn Sidebar(vault: Vault) -> impl IntoView {
    let refs = StoredValue::new_local(places().iter().map(|_| NodeRef::new()).collect::<Vec<_>>());
    let item = move |nav: Nav, icon: &'static str, label: String| {
        let at = places().iter().position(|p| *p == nav).unwrap_or(0);
        let node = refs.with_value(|refs| refs[at]);
        view! { NavItem(vault = vault, nav = nav, icon = icon, label = label, node = node) }
            .into_view()
    };
    let on_key = move |ev: &mut EventCx<'_, events::KeyDown>| {
        let places = places();
        let at = places.iter().position(|p| *p == vault.nav.get_untracked());
        let next = match (&ev.key, at) {
            (Key::Named(NamedKey::ArrowDown), Some(at)) => (at + 1).min(places.len() - 1),
            (Key::Named(NamedKey::ArrowUp), Some(at)) => at.saturating_sub(1),
            (Key::Named(NamedKey::Home), _) => 0,
            (Key::Named(NamedKey::End), _) => places.len() - 1,
            _ => return,
        };
        vault.navigate(places[next]);
        refs.with_value(|refs| refs[next].focus());
        ev.prevent_default();
    };

    view! {
        column(
            class = "vault-sidebar",
            a11y:role = {Role::TabList},
            a11y:label = "Vaults and categories",
            on:key_down = on_key
        ) {
            {item(Nav::All, lucide::LAYERS, "All items".to_owned())}
            {item(Nav::Favourites, lucide::STAR, "Favourites".to_owned())}
            {item(Nav::Watchtower, lucide::SHIELD_ALERT, "Watchtower".to_owned())}
            text(class = "vault-sidebar__heading") {"Vaults"}
            {VaultId::ALL.into_iter().map(|v| item(Nav::Vault(v), v.icon(), v.name().to_owned())).collect::<Vec<_>>()}
            text(class = "vault-sidebar__heading") {"Categories"}
            {Category::ALL.into_iter().map(|c| item(Nav::Category(c), c.icon(), c.name().to_owned())).collect::<Vec<_>>()}
            text(class = "vault-sidebar__heading") {"Tags"}
            {TAGS.into_iter().map(|t| item(Nav::Tag(t), lucide::HASH, t.to_owned())).collect::<Vec<_>>()}
        }
    }
}
