use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::book::{Book, Editing};

/// The name box with the active cell's address, and the formula of the active cell. Both are
/// fields: type `D200` into the name box to go there, or edit the formula here instead of in the
/// cell.
#[component]
pub fn FormulaBar(book: Book) -> impl IntoView {
    view! {
        row(class = "sheet-formula") {
            NameBox(book = book)
            box(class = "sheet-formula__fx", a11y:hidden = true) {
                Lucide(icon = lucide::SQUARE_FUNCTION, size = IconSize::Sm)
            }
            // The same draft as the in-cell editor, so typing in either shows in both.
            Input(
                node_ref = book.bar,
                value = book.draft,
                label = "Formula",
                class = "sheet-formula__input",
                on:focus_in = move |_| book.begin_edit(Editing::Bar, None),
                on:focus_out = move |_| {
                    if book.editing.get_untracked() == Some(Editing::Bar) {
                        book.commit();
                    }
                },
                on:key_down = move |ev| match &ev.key {
                    Key::Named(NamedKey::Enter | NamedKey::Tab) => {
                        ev.prevent_default();
                        let (dc, dr) = if ev.key == Key::Named(NamedKey::Tab) { (1, 0) } else { (0, 1) };
                        book.commit();
                        book.move_by(dc, dr, false);
                        book.port.focus();
                    }
                    Key::Named(NamedKey::Escape) => {
                        book.cancel();
                        book.port.focus();
                    }
                    Key::Named(named) if named.is_modifier() => {}
                    _ => book.stop_pointing(),
                }
            )
        }
    }
}

/// The active cell's address. Enter goes to the cell or range typed into it.
#[component]
fn NameBox(book: Book) -> impl IntoView {
    let name = RwSignal::new_local(String::new());
    let follow = RenderEffect::new(move |_| name.set(book.cursor.get().name()));
    on_cleanup_local(move || drop(follow));

    view! {
        Input(
            value = name,
            label = "Name box",
            class = "sheet-formula__name",
            on:key_down = move |ev| match &ev.key {
                Key::Named(NamedKey::Enter) => {
                    ev.prevent_default();
                    if !book.go_to(&name.get_untracked()) {
                        name.set(book.cursor.get_untracked().name());
                    }
                    book.port.focus();
                }
                Key::Named(NamedKey::Escape) => {
                    name.set(book.cursor.get_untracked().name());
                    book.port.focus();
                }
                _ => {}
            },
            on:focus_out = move |_| name.set(book.cursor.get_untracked().name())
        )
    }
}
