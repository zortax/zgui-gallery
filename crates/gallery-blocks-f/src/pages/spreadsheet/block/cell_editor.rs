use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::addr::Area;
use super::book::{Book, Editing};

/// The field that edits a cell in place. It is placed over the active cell's box exactly, with
/// the cell's own padding and font, so the text does not jump when editing starts.
#[component]
pub fn CellEditor(book: Book) -> impl IntoView {
    let field = book.editor;
    // Once the field exists it takes the focus, with the caret after the text.
    let focus = RenderEffect::new(move |_| {
        if field.get().is_some() {
            field.focus();
            let end = book.draft.get_untracked().len();
            field.set_selection(end..end);
        }
    });
    on_cleanup_local(move || drop(focus));

    let place = move |pick: fn((f32, f32, f32, f32)) -> f32| {
        let at = book.cursor.get();
        Some(format!("{}px", pick(book.rect(Area::spanning(at, at)))))
    };

    view! {
        box(
            class = "sheet-editor",
            style:left = move || place(|r| r.0),
            style:top = move || place(|r| r.1),
            style:width = move || place(|r| r.2),
            style:height = move || place(|r| r.3),
            on:pointer_down:stop = move |_| {},
            on:double_click:stop = move |_| {}
        ) {
            Input(
                node_ref = field,
                value = book.draft,
                label = "Cell contents",
                class = "sheet-editor__field",
                on:key_down = move |ev| on_key(book, ev),
                on:focus_out = move |_| book.commit()
            )
        }
    }
}

/// Enter and Tab finish the entry and move on, Escape puts the cell back. While the entry was
/// started by typing, the arrow keys finish it too, unless a formula is waiting for a reference:
/// then they point at the cell to put in. After F2 they move the caret.
fn on_key(book: Book, ev: &mut EventCx<'_, events::KeyDown>) {
    // Nothing typed here is the grid's business.
    ev.stop_propagation();
    let shift = ev.modifiers.shift();
    let back = if shift { -1 } else { 1 };
    let typing = book.editing.get_untracked() == Some(Editing::Enter);
    let arrow = match &ev.key {
        Key::Named(NamedKey::ArrowUp) => Some((0, -1)),
        Key::Named(NamedKey::ArrowDown) => Some((0, 1)),
        Key::Named(NamedKey::ArrowLeft) => Some((-1, 0)),
        Key::Named(NamedKey::ArrowRight) => Some((1, 0)),
        _ => None,
    };
    if let Some((dc, dr)) = arrow.filter(|_| typing) {
        ev.prevent_default();
        if !book.point_by(dc, dr, shift) {
            book.commit();
            book.move_by(dc, dr, false);
            book.port.focus();
        }
        return;
    }
    let step = match &ev.key {
        Key::Named(NamedKey::Enter) => (0, back),
        Key::Named(NamedKey::Tab) => (back, 0),
        Key::Named(NamedKey::Escape) => {
            ev.prevent_default();
            book.cancel();
            book.port.focus();
            return;
        }
        Key::Named(NamedKey::F2) => {
            book.toggle_edit_mode();
            return;
        }
        Key::Named(named) if named.is_modifier() => return,
        _ => {
            book.stop_pointing();
            return;
        }
    };
    ev.prevent_default();
    book.commit();
    book.move_by(step.0, step.1, false);
    book.port.focus();
}
