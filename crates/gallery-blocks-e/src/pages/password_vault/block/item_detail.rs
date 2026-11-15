use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::detail_toolbar::DetailToolbarProps;
use super::item_body::ItemBodyProps;
use super::vault::Vault;

/// The selected item: a toolbar that stays put, and the item's fields under it.
#[component]
pub fn ItemDetail(vault: Vault) -> impl IntoView {
    // A keyed list of at most one: choosing another item builds its body afresh (and its
    // entrance animation plays), while the toolbar above is never rebuilt.
    let shown = move || vault.selected.get().into_iter().collect::<Vec<_>>();

    view! {
        column(class = "vault-detail") {
            DetailToolbar(vault = vault)
            box(class = "vault-detail__panes") {
                // Items differ in length, so the gutter is always kept and the fields never
                // change width between a short item and a long one.
                box(class = "vault-detail__scroll") {
                    for index in move || shown(), key = |i: &usize| *i {
                        ItemBody(vault = vault, index = index)
                    }
                }
                column(
                    class = "vault-detail__empty",
                    attr:data-shown = move || vault.selected.get().is_none().then(|| "true".to_owned())
                ) {
                    Lucide(icon = lucide::KEY_ROUND)
                    text {"Select an item to see its details"}
                }
            }
        }
    }
}
