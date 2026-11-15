use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::keymap::{HEAD_H, Keymap, ROW_H};
use super::table_head::TableHeadProps;
use super::table_keys::on_key;
use super::table_row::TableRowProps;

/// The scroll container: the headings stick to its top, and under them a canvas as tall as
/// every listed row, of which only the rows on screen are built. Each is placed by a transform
/// from its index, so a new sort or filter slides the rows that stay to their new places.
///
/// The table is one stop for Tab. The arrow keys move the active row, which the table names
/// as its active descendant.
#[component]
pub fn TableBody(keymap: Keymap, seen: Virtualize) -> impl IntoView {
    let place = ContextMenuPlace::current();
    let height = move || {
        let rows = keymap.listing.with(|l| l.order.len());
        Some(format!("{}px", rows as f32 * ROW_H))
    };
    let shown = move || {
        let window = seen.window();
        keymap.listing.with(|l| {
            l.order
                .iter()
                .skip(window.first)
                .take(window.count)
                .copied()
                .collect::<Vec<_>>()
        })
    };

    view! {
        scroll(
            node_ref = keymap.port,
            class = "keymap-body",
            tabindex = Focus::Sequential,
            a11y:role = {Role::Grid},
            a11y:label = "Keybindings",
            a11y:active_descendant = move || keymap.active_row.id(),
            var:--keymap-top = {Some(format!("{HEAD_H}px"))},
            on:key_down = move |ev| on_key(keymap, place, ev),
            on:focus_in = move |_| keymap.table_focused.set(true),
            on:focus_out = move |_| keymap.table_focused.set(false)
        ) {
            TableHead(keymap = keymap)
            box(class = "keymap-canvas", style:height = height) {
                for id in move || shown(), key = |id: &u32| *id {
                    TableRow(keymap = keymap, id = id)
                }
            }
        }
    }
}
