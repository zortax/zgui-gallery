use zgui::prelude::*;

use super::data::ROW_BYTES;
use super::doc::{HexDoc, ROW, Side};

/// What a key does while the grid has focus. Returns whether it was handled, so the caller can
/// stop the framework's own default (Tab moving focus, for one).
pub fn grid_key(doc: HexDoc, ev: &EventCx<'_, events::KeyDown>) -> bool {
    let extend = ev.modifiers.shift();
    let ctrl = ev.modifiers.control();
    let row = ROW_BYTES as isize;
    let page = {
        let scale = doc.port.scale();
        let port = doc.port.scroll_position().scrollport.height.0 / scale;
        ((port / ROW).floor() as isize - 1).max(1) * row
    };
    let at = doc.cursor.get_untracked();
    match &ev.key {
        Key::Named(NamedKey::ArrowLeft) => doc.step(-1, extend),
        Key::Named(NamedKey::ArrowRight) => doc.step(1, extend),
        Key::Named(NamedKey::ArrowUp) => doc.step(-row, extend),
        Key::Named(NamedKey::ArrowDown) => doc.step(row, extend),
        Key::Named(NamedKey::PageUp) => doc.step(-page, extend),
        Key::Named(NamedKey::PageDown) => doc.step(page, extend),
        Key::Named(NamedKey::Home) if ctrl => doc.step(-(at as isize), extend),
        Key::Named(NamedKey::End) if ctrl => doc.step(doc.len() as isize, extend),
        Key::Named(NamedKey::Home) => doc.step(-((at % ROW_BYTES) as isize), extend),
        Key::Named(NamedKey::End) => doc.step((ROW_BYTES - 1 - at % ROW_BYTES) as isize, extend),
        // Tab swaps between the hex and text columns, as in every hex editor; Shift+Tab still
        // leaves the grid, so the keyboard is never trapped.
        Key::Named(NamedKey::Tab) if !extend => doc.side.update(|side| {
            *side = match side {
                Side::Hex => Side::Text,
                Side::Text => Side::Hex,
            }
        }),
        Key::Named(NamedKey::Escape) => doc.place(at, false),
        key if ctrl => match key.as_str().map(str::to_ascii_lowercase).as_deref() {
            Some("z") if extend => doc.redo(),
            Some("z") => doc.undo(),
            Some("y") => doc.redo(),
            Some("a") => doc.select_all(),
            _ => return false,
        },
        key => {
            let Some(text) = key.inserted_text() else {
                return false;
            };
            let mut chars = text.chars();
            let (Some(c), None) = (chars.next(), chars.next()) else {
                return false;
            };
            match doc.side.get_untracked() {
                Side::Hex => match c.to_digit(16) {
                    Some(digit) => doc.type_nibble(digit as u8),
                    None => return false,
                },
                Side::Text if c.is_ascii() && !c.is_ascii_control() => doc.type_char(c as u8),
                Side::Text => return false,
            }
        }
    }
    true
}
