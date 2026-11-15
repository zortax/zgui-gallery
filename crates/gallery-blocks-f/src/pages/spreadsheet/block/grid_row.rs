use zgui::prelude::*;
use zgui::{component, view};

use super::addr::{Addr, COLS};
use super::book::{Book, Press};
use super::grid_cell::GridCellProps;

/// One row: its number, which sticks to the left edge, and a cell per column.
#[component]
pub fn GridRow(book: Book, row: u32) -> impl IntoView {
    let cells = (0..COLS)
        .map(|col| view! { GridCell(book = book, at = Addr::new(col, row)) }.into_view())
        .collect::<Vec<_>>();
    let selected = move || {
        let area = book.area();
        if !area.has_row(row) {
            None
        } else if area.is_full_width() {
            Some("whole".to_owned())
        } else {
            Some("part".to_owned())
        }
    };

    view! {
        row(class = "sheet-row", a11y:role = {Role::Row}) {
            box(
                class = "sheet-rownum",
                attr:data-selected = selected,
                on:pointer_down = move |ev| {
                    if ev.button == Some(PointerButton::Primary) {
                        book.press(Press::Rows, ev.position.x.0, ev.position.y.0, ev.modifiers.shift());
                    }
                },
                on:double_click:stop = move |_| {}
            ) {
                text {{(row + 1).to_string()}}
            }
            {cells}
        }
    }
}
