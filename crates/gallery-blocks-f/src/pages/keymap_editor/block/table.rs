use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::keymap::{Keymap, ROW_H};
use super::row_menu::RowMenuProps;
use super::table_body::TableBodyProps;
use super::table_empty::TableEmptyProps;

/// The keybindings: a scrolled table with sticky headings, its rows' context menu, and what
/// floats over it when a search finds nothing.
#[component]
pub fn Table(keymap: Keymap) -> impl IntoView {
    // `Virtualize` follows the scroll position and answers which rows are worth building. Rows
    // are a declared height, so it needs nothing measured.
    let count = Signal::derive_local(move || keymap.listing.with(|l| l.order.len()));
    let seen = Virtualize::new(keymap.port, count, ROW_H, 4);
    let empty = Signal::derive_local(move || count.get() == 0);

    view! {
        box(class = "keymap-table") {
            // A right press on a row selects it first and then asks for this menu, so the menu
            // is about the row under the pointer.
            ContextMenu {
                ContextMenuTrigger(class = "keymap-table__area") {
                    TableBody(keymap = keymap, seen = seen)
                }
                ContextMenuContent { RowMenu(keymap = keymap) }
            }
            TableEmpty(empty = empty)
        }
    }
}
