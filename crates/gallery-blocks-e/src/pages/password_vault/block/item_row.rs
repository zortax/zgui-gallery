use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::letter_tile::LetterTileProps;
use super::vault::Vault;

/// Every row's height, in CSS pixels, as `block.css` sets it. Rows are placed at multiples
/// of it, which is what lets them slide.
pub const ROW_HEIGHT: f32 = 52.0;

/// One item in the list: its tile, title and the line under it, and marks for a favourite
/// and for a Watchtower finding. Both marks have their place whether they show or not.
///
/// The row is not a tab stop of its own: the list is, and the arrow keys move the selection.
#[component]
pub fn ItemRow(vault: Vault, index: usize, node: NodeRef) -> impl IntoView {
    let slot = move || {
        vault
            .rows
            .with(|rows| rows.iter().position(|i| *i == index))
    };
    // A hidden row keeps its last place, so it fades out where it was rather than flying off.
    let last = StoredValue::new(0usize);
    let place = move || {
        if let Some(at) = slot() {
            last.set_value(at);
        }
        last.get_value()
    };
    let transform = move || Some(format!("translateY({}px)", place() as f32 * ROW_HEIGHT));
    let hidden = move || slot().is_none();
    let selected = move || vault.selected.get() == Some(index);
    let flag = |on: bool| on.then(|| "true".to_owned());
    let favourite = move || vault.with_item(index, |item| item.favourite);
    let flagged = move || vault.reports.with(|r| r.iter().any(|r| r.index == index));

    view! {
        box(
            class = "vault-row-slot",
            style:transform = transform,
            attr:data-hidden = move || flag(hidden()),
            a11y:hidden = move || hidden()
        ) {
            control(
                class = "vault-row",
                node_ref = node,
                tabindex = Focus::Programmatic,
                attr:data-selected = move || flag(selected()),
                a11y:role = {Role::ListBoxOption},
                a11y:label = move || vault.with_item(index, |item| item.title.clone()),
                a11y:selected = move || selected(),
                on:click = move |_| vault.select(Some(index)),
                on:pointer_down = move |ev| {
                    if ev.button == Some(PointerButton::Secondary) {
                        vault.select(Some(index));
                    }
                }
            ) {
                LetterTile(vault = vault, index = index)
                column(class = "vault-row__text") {
                    text(class = "vault-row__title") {{move || vault.with_item(index, |i| i.title.clone())}}
                    text(class = "vault-row__subtitle") {{move || vault.with_item(index, |i| i.subtitle())}}
                }
                box(class = "vault-row__mark vault-row__mark--star", attr:data-on = move || flag(favourite())) {
                    Lucide(icon = lucide::STAR, size = IconSize::Sm)
                }
                box(class = "vault-row__mark vault-row__mark--alert", attr:data-on = move || flag(flagged())) {
                    Lucide(icon = lucide::TRIANGLE_ALERT, size = IconSize::Sm)
                }
            }
        }
    }
}
