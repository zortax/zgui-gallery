use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::clipboard_status::ClipboardStatusProps;
use super::data::VaultId;
use super::vault::Vault;

/// The line along the bottom: sync, how much the vault holds, the clipboard, and when the
/// vault locks itself.
#[component]
pub fn StatusBar(vault: Vault) -> impl IntoView {
    let totals = move || {
        let items = vault.items.with(Vec::len);
        format!("{items} items in {} vaults", VaultId::ALL.len())
    };
    let idle = move || {
        let left = vault.idle_left.get();
        format!("{:02}:{:02}", left / 60, left % 60)
    };
    let soon = move || (vault.idle_left.get() <= 30).then(|| "true".to_owned());

    view! {
        row(class = "vault-status", a11y:role = {Role::Status}) {
            row(class = "vault-status__item vault-status__sync") {
                Lucide(icon = lucide::CLOUD_CHECK, size = IconSize::Sm)
                text {"Synced"}
            }
            text(class = "vault-status__item") {{move || totals()}}
            spacer()
            ClipboardStatus(vault = vault)
            row(class = "vault-status__item vault-status__lock", attr:data-soon = soon) {
                Lucide(icon = lucide::TIMER, size = IconSize::Sm)
                text {"Locks in"}
                text(class = "vault-status__idle") {{move || idle()}}
            }
        }
    }
}
