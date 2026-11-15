use zgui::prelude::*;
use zgui::{component, view};

use super::addr::Area;
use super::book::{Book, Press};
use super::point::Pointing;

/// The selection, the active cell, the fill handle and the fill preview, drawn over the cells
/// as boxes placed from the column widths. Moving the selection moves four boxes; no cell is
/// restyled, so nothing in the grid can shift.
#[component]
pub fn SelectionLayer(book: Book) -> impl IntoView {
    let px = |v: f32| Some(format!("{v}px"));
    let place = move |area: Area, pick: fn((f32, f32, f32, f32)) -> f32| px(pick(book.rect(area)));
    let cursor = move || Area::spanning(book.cursor.get(), book.cursor.get());
    let fill = move || book.fill_to.get().unwrap_or_else(|| book.area());
    let pointed = move || {
        book.pointing
            .with(|p| p.as_ref().map(Pointing::area))
            .unwrap_or_else(cursor)
    };

    view! {
        box(
            class = "sheet-selection",
            attr:data-single = move || book.area().is_cell().then(|| "true".to_owned()),
            style:left = move || place(book.area(), |r| r.0),
            style:top = move || place(book.area(), |r| r.1),
            style:width = move || place(book.area(), |r| r.2),
            style:height = move || place(book.area(), |r| r.3)
        )
        box(
            class = "sheet-cursor",
            style:left = move || place(cursor(), |r| r.0),
            style:top = move || place(cursor(), |r| r.1),
            style:width = move || place(cursor(), |r| r.2),
            style:height = move || place(cursor(), |r| r.3)
        )
        box(
            class = "sheet-fill-preview",
            attr:data-active = move || book.fill_to.get().map(|_| "true".to_owned()),
            style:left = move || place(fill(), |r| r.0),
            style:top = move || place(fill(), |r| r.1),
            style:width = move || place(fill(), |r| r.2),
            style:height = move || place(fill(), |r| r.3)
        )
        // A small square on the selection's bottom-right corner. Dragging it extends the
        // selection's series or formulas over the cells it is dragged across.
        box(
            class = "sheet-fill-handle",
            a11y:label = "Fill handle",
            attr:data-hidden = move || book.editing.get().map(|_| "true".to_owned()),
            style:left = move || place(book.area(), |r| r.0 + r.2),
            style:top = move || place(book.area(), |r| r.1 + r.3),
            on:pointer_down = move |ev| {
                if ev.button == Some(PointerButton::Primary) {
                    book.press(Press::Fill, ev.position.x.0, ev.position.y.0, false);
                }
            },
            on:double_click:stop = move |_| {}
        )
        // The reference a formula being typed points at, outlined as the cells are pressed
        // into it.
        box(
            class = "sheet-point",
            attr:data-active = move || book.pointing.with(|p| p.as_ref().map(|_| "true".to_owned())),
            style:left = move || place(pointed(), |r| r.0),
            style:top = move || place(pointed(), |r| r.1),
            style:width = move || place(pointed(), |r| r.2),
            style:height = move || place(pointed(), |r| r.3)
        )
    }
}
