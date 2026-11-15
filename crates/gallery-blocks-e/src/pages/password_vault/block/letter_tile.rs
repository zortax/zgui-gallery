use zgui::prelude::*;
use zgui::{component, view};

use super::item::Item;
use super::vault::Vault;

/// An item's icon: the first letter of its title on the site's colour, where a real vault
/// would show the site's favicon. The colour is content, so it is the same in every theme.
#[component]
pub fn LetterTile(
    vault: Vault,
    index: usize,
    #[prop(default = false)] large: bool,
) -> impl IntoView {
    let colour = vault.with_item(index, |item| item.spec().tile);
    view! {
        box(
            class = "vault-tile",
            attr:data-size = large.then(|| "large".to_owned()),
            var:--tile = colour,
            a11y:hidden = true
        ) {
            text {{move || vault.with_item(index, Item::letter)}}
        }
    }
}
