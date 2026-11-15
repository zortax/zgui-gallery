use zgui::prelude::*;

use super::addr::Addr;
use super::book::{Book, Editing};

/// How far Page Up and Page Down move.
const PAGE: i32 = 20;

/// The grid's keys while no cell is being edited.
///
/// Arrows, Tab and Enter move the active cell; Shift with an arrow grows the selection and Ctrl
/// with an arrow runs to the edge of the data. Typing starts an entry that replaces the cell,
/// F2 edits what it holds, Delete empties the selection. Ctrl with Page Up or Page Down opens
/// the sheet before or after.
pub fn on_key(book: Book, ev: &mut EventCx<'_, events::KeyDown>) {
    if book.editing.get_untracked().is_some() {
        return;
    }
    let shift = ev.modifiers.shift();
    let command = ev.modifiers.primary();
    let back = if shift { -1 } else { 1 };
    let arrow = |dc: i32, dr: i32| {
        if command {
            book.jump(dc, dr, shift);
        } else {
            book.move_by(dc, dr, shift);
        }
    };
    match &ev.key {
        Key::Named(NamedKey::ArrowUp) => arrow(0, -1),
        Key::Named(NamedKey::ArrowDown) => arrow(0, 1),
        Key::Named(NamedKey::ArrowLeft) => arrow(-1, 0),
        Key::Named(NamedKey::ArrowRight) => arrow(1, 0),
        Key::Named(NamedKey::Tab) => book.move_by(back, 0, false),
        Key::Named(NamedKey::Enter) => book.move_by(0, back, false),
        Key::Named(NamedKey::PageDown) if command => book.open_next_sheet(1),
        Key::Named(NamedKey::PageUp) if command => book.open_next_sheet(-1),
        Key::Named(NamedKey::PageDown) => book.move_by(0, PAGE, shift),
        Key::Named(NamedKey::PageUp) => book.move_by(0, -PAGE, shift),
        Key::Named(NamedKey::Home) => {
            let row = if command {
                0
            } else {
                book.cursor.get_untracked().row
            };
            book.select(Addr::new(0, row), shift);
        }
        Key::Named(NamedKey::F2) => book.begin_edit(Editing::Edit, None),
        Key::Named(NamedKey::Delete | NamedKey::Backspace) => book.clear(),
        Key::Named(NamedKey::Escape) => book.anchor.set(book.cursor.get_untracked()),
        Key::Character(text) if command => match text.to_ascii_lowercase().as_str() {
            "b" => book.toggle_bold(),
            "i" => book.toggle_italic(),
            "z" if shift => book.redo(),
            "z" => book.undo(),
            "y" => book.redo(),
            "a" => book.select_all(),
            "c" => book.copy(),
            "v" => book.paste(),
            _ => return,
        },
        Key::Character(text) if !ev.modifiers.alt() => {
            book.begin_edit(Editing::Enter, Some(text.to_string()));
        }
        _ => return,
    }
    // A key the grid used is not also an enclosing view's.
    ev.prevent_default();
    ev.stop_propagation();
}
