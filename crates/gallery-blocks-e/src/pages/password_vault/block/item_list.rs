use gallery_kit::icons::{LucideProps, lucide};
use zgui::geom::{DevicePx, Point};
use zgui::prelude::*;
use zgui::vocab::NodeId;
use zgui::{component, view};

use super::data::ITEMS;
use super::item_menu::ItemMenuProps;
use super::item_row::{ItemRowProps, ROW_HEIGHT};
use super::vault::Vault;

/// The items the sidebar and the search admit, as rows of one height placed by `transform`.
///
/// One row is mounted per item and stays mounted. Filtering only changes where a row is
/// placed and whether it shows, so rows slide up and fade instead of being rebuilt.
#[component]
pub fn ItemList(vault: Vault) -> impl IntoView {
    let scroller = NodeRef::new();
    let nodes = StoredValue::new_local(ITEMS.iter().map(|_| NodeRef::new()).collect::<Vec<_>>());
    let height = move || {
        Some(format!(
            "{}px",
            vault.rows.with(Vec::len) as f32 * ROW_HEIGHT
        ))
    };
    let count = move || match vault.rows.with(Vec::len) {
        1 => "1 item".to_owned(),
        n => format!("{n} items"),
    };
    let empty = move || vault.rows.with(Vec::is_empty);
    let no_match = move || {
        let query = vault.query.get();
        if query.trim().is_empty() {
            "Nothing here yet".to_owned()
        } else {
            format!("No items match “{}”", query.trim())
        }
    };

    // Scrolls the least that brings a row wholly into view.
    let reveal = move |index: usize| {
        let Some(slot) = vault
            .rows
            .with_untracked(|r| r.iter().position(|i| *i == index))
        else {
            return;
        };
        let (scale, position) = (scroller.scale(), scroller.scroll_position());
        let (top, port) = (
            position.offset.y.0 / scale,
            position.scrollport.height.0 / scale,
        );
        let y = slot as f32 * ROW_HEIGHT;
        let target = if y < top {
            y
        } else if y + ROW_HEIGHT > top + port {
            y + ROW_HEIGHT - port
        } else {
            return;
        };
        let offset = Point::new(DevicePx(0.0), DevicePx(target * scale));
        scroller.scroll_to(ScrollTarget::Offset(offset), ScrollBehavior::Smooth);
    };
    let on_key = move |ev: &mut EventCx<'_, events::KeyDown>| {
        match &ev.key {
            Key::Named(NamedKey::ArrowDown) => vault.step_selection(1),
            Key::Named(NamedKey::ArrowUp) => vault.step_selection(-1),
            Key::Named(NamedKey::PageDown) => vault.step_selection(8),
            Key::Named(NamedKey::PageUp) => vault.step_selection(-8),
            Key::Named(NamedKey::Home) => vault.step_selection(isize::MIN / 2),
            Key::Named(NamedKey::End) => vault.step_selection(isize::MAX / 2),
            Key::Named(NamedKey::Enter) => vault.begin_edit(),
            _ => return,
        }
        if let Some(index) = vault.selected.get_untracked() {
            reveal(index);
        }
        ev.prevent_default();
    };
    // The list keeps the focus while the arrows walk it, so the selected row is named to a
    // screen reader as the active descendant.
    let active = move || {
        let node = vault
            .selected
            .get()
            .and_then(|i| nodes.with_value(|nodes| nodes[i].get()));
        NodeId(node.map_or(0, |node| node.as_u64()))
    };

    view! {
        column(class = "vault-list") {
            row(class = "vault-list__head") {
                text(class = "vault-list__title") {{move || vault.nav.get().title()}}
                text(class = "vault-list__count", a11y:live = zgui::vocab::Live::Polite) {{move || count()}}
            }
            box(
                class = "vault-list__body",
                tabindex = Focus::Sequential,
                a11y:role = {Role::ListBox},
                a11y:label = "Items",
                a11y:active_descendant = active,
                on:key_down = on_key
            ) {
                // `overflow-y: scroll` keeps the gutter when a search leaves few rows, so the
                // rows never change width.
                box(class = "vault-list__scroll", node_ref = scroller) {
                    ItemMenu(vault = vault) {
                        box(class = "vault-list__rows", style:height = height) {
                            for index in move || (0..ITEMS.len()).collect::<Vec<_>>(), key = |i: &usize| *i {
                                ItemRow(vault = vault, index = index, node = nodes.with_value(|n| n[index]))
                            }
                        }
                    }
                }
                // Floats over the empty list, so nothing moves when it appears.
                column(
                    class = "vault-list__empty",
                    attr:data-shown = move || empty().then(|| "true".to_owned())
                ) {
                    Lucide(icon = lucide::SEARCH_X)
                    text {{move || no_match()}}
                }
            }
        }
    }
}
