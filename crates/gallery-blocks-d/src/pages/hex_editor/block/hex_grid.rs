use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::ROW_BYTES;
use super::doc::{HexDoc, ROW, Side};
use super::hex_row::HexRowProps;
use super::keys::grid_key;

/// The offset, hex and text columns over the whole file.
///
/// Only the rows on screen exist: `VirtualList` builds a row from its index as it scrolls in.
/// The file is a few hundred rows long, so the list always overflows and its scrollbar is always
/// there, and the column header above it never has to account for one appearing.
#[component]
pub fn HexGrid(doc: HexDoc) -> impl IntoView {
    let column = move || doc.cursor.get() % ROW_BYTES;
    let heads = (0..ROW_BYTES)
        .map(|col| {
            view! {
                text(
                    class = "hexed-head__col",
                    attr:data-split = (col == 7).then(|| "true".to_owned()),
                    attr:data-current = move || (column() == col).then(|| "true".to_owned())
                ) {{format!("{col:02X}")}}
            }
            .into_view()
        })
        .collect::<Vec<_>>();
    let side = move || match doc.side.get() {
        Side::Hex => "hex",
        Side::Text => "text",
    };

    view! {
        column(
            node_ref = doc.grid,
            class = "hexed-grid",
            tabindex = Focus::Sequential,
            a11y:role = {Role::Grid},
            a11y:label = "Bytes",
            a11y:description = "Arrows move, Shift extends, hex digits overwrite, Tab swaps columns",
            attr:data-side = move || Some(side().to_owned()),
            on:focus_in = move |_| doc.focused.set(true),
            on:focus_out = move |_| doc.focused.set(false),
            on:key_down = move |ev| {
                if grid_key(doc, ev) {
                    ev.prevent_default();
                    ev.stop_propagation();
                }
            }
        ) {
            row(class = "hexed-head") {
                // The labels sit in boxes sized in the grid's own `ch`, so the header columns
                // line up with the rows below even though the labels are set in another font.
                box(class = "hexed-head__offset") { text(class = "hexed-head__label") {"Offset"} }
                row(class = "hexed-head__hex") {{heads}}
                box(class = "hexed-head__text") { text(class = "hexed-head__label") {"Decoded text"} }
            }
            VirtualList(
                count = doc.rows(),
                row_size = ROW,
                overscan = 6,
                label = "Rows",
                node_ref = doc.port,
                class = "hexed-grid__rows",
                row = move |index: usize| view! { HexRow(doc = doc, row = index) }
            )
        }
    }
}
