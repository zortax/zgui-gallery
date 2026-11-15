use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::addr::ROWS;
use super::book::{Book, Editing, Press, ROW_H};
use super::cell_editor::CellEditorProps;
use super::column_header::ColumnHeadersProps;
use super::grid_keys::on_key;
use super::grid_row::GridRowProps;
use super::selection_layer::SelectionLayerProps;

/// The cells: a scroll container over a canvas as large as the whole sheet, a thousand rows
/// by twenty-six columns, of which only the rows on screen are built.
#[component]
pub fn Grid(book: Book) -> impl IntoView {
    // `Virtualize` follows the scroll position and answers which rows are worth building. Rows
    // are a declared height, so it needs nothing measured.
    let seen = Virtualize::new(book.port, Signal::stored_local(ROWS as usize), ROW_H, 6);
    let in_cell = move || matches!(book.editing.get(), Some(Editing::Enter | Editing::Edit));
    let px = |v: f32| Some(format!("{v}px"));

    view! {
        scroll(
            node_ref = book.port,
            class = "sheet-grid",
            tabindex = Focus::Sequential,
            a11y:role = {Role::Grid},
            a11y:label = "Cells",
            on:key_down = move |ev| on_key(book, ev)
        ) {
            box(
                node_ref = book.canvas,
                class = "sheet-canvas",
                var:--sheet-cols = move || Some(book.tracks()),
                var:--sheet-row = {px(ROW_H)},
                style:width = move || px(book.extent().0),
                style:height = move || px(book.extent().1),
                // A press on a letter, a row number or the fill handle has already told the book
                // what it drags. Whatever was pressed, the canvas holds the pointer, so every
                // move and the release come here.
                on:pointer_down = move |ev| {
                    if ev.button == Some(PointerButton::Primary) {
                        if !book.is_pressed() {
                            book.press(Press::Cells, ev.position.x.0, ev.position.y.0, ev.modifiers.shift());
                        }
                        ev.capture_pointer();
                        // The book moves the focus itself: to the grid, or nowhere while a
                        // formula is being pointed, so the field it is typed in keeps it.
                        ev.prevent_default();
                    }
                },
                on:pointer_move = move |ev| {
                    if book.is_pressed() {
                        book.drag(ev.position.x.0, ev.position.y.0);
                    }
                },
                on:pointer_up = move |ev| {
                    if book.is_pressed() {
                        ev.release_pointer();
                        book.release();
                    }
                },
                on:pointer_cancel = move |ev| {
                    ev.release_pointer();
                    book.release();
                },
                on:double_click = move |_| book.begin_edit(Editing::Edit, None)
            ) {
                ColumnHeaders(book = book)
                column(class = "sheet-rows", style:padding-top = move || px(seen.window().lead)) {
                    for row in move || seen.indices(), key = |row: &usize| *row {
                        GridRow(book = book, row = row as u32)
                    }
                }
                SelectionLayer(book = book)
                if move || in_cell() {
                    CellEditor(book = book)
                } else {}
            }
        }
    }
}
