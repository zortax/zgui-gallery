use zgui::prelude::*;
use zgui_ui::prelude::*;

use super::console::Console;
use super::copy::copy_line;

/// What a key does while the log has focus. Returns whether it was handled.
pub fn list_key(
    console: Console,
    toasts: Option<ToastQueue>,
    ev: &EventCx<'_, events::KeyDown>,
) -> bool {
    let page = console.page_rows().saturating_sub(1).max(1) as isize;
    match &ev.key {
        Key::Named(NamedKey::ArrowUp) => console.step(-1),
        Key::Named(NamedKey::ArrowDown) => console.step(1),
        Key::Named(NamedKey::PageUp) => console.step(-page),
        Key::Named(NamedKey::PageDown) => console.step(page),
        Key::Named(NamedKey::Home) => console.select_at(0),
        // End goes back to the newest line and follows it, as the pill does.
        Key::Named(NamedKey::End) => console.resume(),
        Key::Named(NamedKey::Escape) if console.selected.get_untracked().is_some() => {
            console.selected.set(None);
        }
        key if ev.modifiers.control()
            && key
                .as_str()
                .is_some_and(|key| key.eq_ignore_ascii_case("c")) =>
        {
            match console.selected.get_untracked() {
                Some(id) => copy_line(console, id, toasts),
                None => return false,
            }
        }
        _ => return false,
    }
    true
}
