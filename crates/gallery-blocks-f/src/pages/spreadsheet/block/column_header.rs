use zgui::prelude::*;
use zgui::reactive::UnsyncCallback;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::addr::{COLS, col_name};
use super::book::{Book, Press};
use super::model::DEFAULT_WIDTH;

/// The strip of column letters. It sticks to the top of the grid as the rows scroll under it,
/// and its corner sticks to the left as well.
#[component]
pub fn ColumnHeaders(book: Book) -> impl IntoView {
    let heads = (0..COLS)
        .map(|col| view! { ColumnHeader(book = book, col = col) }.into_view())
        .collect::<Vec<_>>();
    view! {
        row(class = "sheet-heads", a11y:role = {Role::Row}) {
            box(
                class = "sheet-corner",
                a11y:label = "Select all",
                on:pointer_down = move |ev| {
                    ev.stop_propagation();
                    book.commit();
                    book.select_all();
                    book.port.focus();
                }
            ) {}
            {heads}
        }
    }
}

/// One column letter. Pressing it selects the column, dragging across letters selects several,
/// and the grip on its right edge resizes it.
#[component]
fn ColumnHeader(book: Book, col: u16) -> impl IntoView {
    let cell = NodeRef::new();
    let name = col_name(col);
    let selected = move || {
        let area = book.area();
        if !area.has_col(col) {
            None
        } else if area.is_full_height() {
            Some("whole".to_owned())
        } else {
            Some("part".to_owned())
        }
    };
    view! {
        box(
            node_ref = cell,
            class = "sheet-head",
            a11y:role = {Role::ColumnHeader},
            attr:data-selected = selected,
            on:pointer_down = move |ev| {
                if ev.button == Some(PointerButton::Primary) {
                    book.press(Press::Columns, ev.position.x.0, ev.position.y.0, ev.modifiers.shift());
                }
            },
            on:double_click:stop = move |_| {}
        ) {
            text {{name.clone()}}
            // The grip reports the width it wants; the book keeps one width per column, and every
            // row's track list follows it.
            ColumnResizer(
                header = cell,
                label = format!("column {name}"),
                on_resize = UnsyncCallback::new(move |width: f32| book.set_width(col, width)),
                on_reset = UnsyncCallback::new(move |()| book.set_width(col, DEFAULT_WIDTH)),
                class = "sheet-head__grip"
            )
        }
    }
}
