use zgui::prelude::*;
use zgui_ui::prelude::*;

use super::export_menu::export;
use super::grid::Grid;

/// What a key does while the grid has focus. Returns whether it was handled.
///
/// The arrows move the cell and Shift stretches the selection; Ctrl jumps to the edge, Page
/// Up and Down move a screenful, Home and End go to the first and last column. Ctrl+A selects
/// everything, Ctrl+C copies the selection, Escape lets it go.
pub fn grid_key(grid: Grid, toasts: Option<ToastQueue>, ev: &EventCx<'_, events::KeyDown>) -> bool {
    let (ctrl, shift) = (ev.modifiers.control(), ev.modifiers.shift());
    let far = if ctrl { 1_000_000 } else { 1 };
    let page = grid.page_rows() as isize;
    let letter = |c: &str| ev.key.as_str().is_some_and(|k| k.eq_ignore_ascii_case(c));
    match &ev.key {
        Key::Named(NamedKey::ArrowUp) => grid.move_by(-far, 0, shift),
        Key::Named(NamedKey::ArrowDown) => grid.move_by(far, 0, shift),
        Key::Named(NamedKey::ArrowLeft) => grid.move_by(0, -far, shift),
        Key::Named(NamedKey::ArrowRight) => grid.move_by(0, far, shift),
        Key::Named(NamedKey::PageUp) => grid.move_by(-page, 0, shift),
        Key::Named(NamedKey::PageDown) => grid.move_by(page, 0, shift),
        Key::Named(NamedKey::Home) => {
            grid.move_by(if ctrl { -1_000_000 } else { 0 }, -1_000, shift)
        }
        Key::Named(NamedKey::End) => grid.move_by(if ctrl { 1_000_000 } else { 0 }, 1_000, shift),
        Key::Named(NamedKey::Escape) if grid.cells.get_untracked().is_some() => {
            grid.cells.set(None)
        }
        _ if ctrl && letter("a") => grid.select_all(),
        _ if ctrl && letter("c") && grid.cells.get_untracked().is_some() => {
            export(grid, None, toasts)
        }
        _ => return false,
    }
    true
}
