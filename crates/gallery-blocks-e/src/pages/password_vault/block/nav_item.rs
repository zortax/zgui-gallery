use gallery_kit::icons::{IconSize, LucideProps};
use zgui::prelude::*;
use zgui::{component, view};

use super::vault::{Nav, Vault};

/// One place in the sidebar, with how many items it holds.
///
/// Only the selected place is a tab stop; the sidebar's arrow keys reach the others.
#[component]
pub fn NavItem(
    vault: Vault,
    nav: Nav,
    icon: &'static str,
    label: String,
    node: NodeRef,
) -> impl IntoView {
    let selected = move || vault.nav.get() == nav;
    // Watchtower counts what it found; everywhere else counts items, whatever the search.
    let count = move || match nav {
        Nav::Watchtower => vault.reports.with(Vec::len),
        _ => vault
            .items
            .with(|items| items.iter().filter(|i| nav.admits(i)).count()),
    };
    let alert = matches!(nav, Nav::Watchtower).then(|| "true".to_owned());

    view! {
        control(
            class = "vault-nav",
            node_ref = node,
            tabindex = move || if selected() { Focus::Sequential } else { Focus::Programmatic },
            attr:data-selected = move || selected().then(|| "true".to_owned()),
            attr:data-alert = alert,
            a11y:role = {Role::Tab},
            a11y:label = label.clone(),
            a11y:selected = move || selected(),
            on:click = move |_| vault.navigate(nav)
        ) {
            Lucide(icon = icon, size = IconSize::Sm, class = "vault-nav__icon")
            text(class = "vault-nav__label") {{label.clone()}}
            text(class = "vault-nav__count") {{move || count().to_string()}}
        }
    }
}
