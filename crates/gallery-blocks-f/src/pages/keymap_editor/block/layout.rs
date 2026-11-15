//! The keyboard drawn at the top: an ANSI layout with a function row, the navigation cluster
//! and the arrows, every key at its real width.

use zgui::prelude::*;
use zgui::vocab::{KeyEvent, KeyLocation};

/// One key of the drawn keyboard.
///
/// Positions and widths are in quarter units, a unit being the width of a letter key, so the
/// board is a CSS grid of 74 equal columns (18.5 units) and Tab, at 1.5 units, spans six of them.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Cap {
    /// The position's standard code (`KeyCode::as_str`), which is what a binding stores.
    pub code: &'static str,
    /// How a binding written by hand names the key: `k`, `pagedown`, `[`.
    pub token: &'static str,
    /// The legend printed on the cap.
    pub label: &'static str,
    /// The legend printed above it, for a key that types something else with Shift.
    pub upper: &'static str,
    /// The first quarter-unit column, and how many it spans.
    pub x: u8,
    pub w: u8,
    /// 0 is the function row; 1–5 are the main block, the digits first.
    pub row: u8,
    /// The modifier this key holds down, for Ctrl, Shift, Alt and Super.
    pub modifier: Modifiers,
}

/// A key that types `label` (and `upper` with Shift), one unit wide.
const fn key(
    code: &'static str,
    token: &'static str,
    label: &'static str,
    upper: &'static str,
    x: u8,
    row: u8,
) -> Cap {
    Cap {
        code,
        token,
        label,
        upper,
        x,
        w: 4,
        row,
        modifier: Modifiers::NONE,
    }
}

/// A named key of any width.
const fn wide(
    code: &'static str,
    token: &'static str,
    label: &'static str,
    x: u8,
    w: u8,
    row: u8,
) -> Cap {
    Cap {
        code,
        token,
        label,
        upper: "",
        x,
        w,
        row,
        modifier: Modifiers::NONE,
    }
}

/// A modifier key.
const fn modifier(
    code: &'static str,
    label: &'static str,
    x: u8,
    w: u8,
    row: u8,
    held: Modifiers,
) -> Cap {
    Cap {
        code,
        token: "",
        label,
        upper: "",
        x,
        w,
        row,
        modifier: held,
    }
}

#[rustfmt::skip]
pub const CAPS: &[Cap] = &[
    // The function row: Escape, a unit of space, then F1–F12 in fours a half unit apart.
    wide("Escape", "escape", "Esc", 0, 4, 0),
    wide("F1", "f1", "F1", 8, 4, 0), wide("F2", "f2", "F2", 12, 4, 0),
    wide("F3", "f3", "F3", 16, 4, 0), wide("F4", "f4", "F4", 20, 4, 0),
    wide("F5", "f5", "F5", 26, 4, 0), wide("F6", "f6", "F6", 30, 4, 0),
    wide("F7", "f7", "F7", 34, 4, 0), wide("F8", "f8", "F8", 38, 4, 0),
    wide("F9", "f9", "F9", 44, 4, 0), wide("F10", "f10", "F10", 48, 4, 0),
    wide("F11", "f11", "F11", 52, 4, 0), wide("F12", "f12", "F12", 56, 4, 0),
    wide("PrintScreen", "printscreen", "PrtSc", 62, 4, 0),
    wide("ScrollLock", "scrolllock", "ScrLk", 66, 4, 0),
    wide("Pause", "pause", "Pause", 70, 4, 0),
    // The digits.
    key("Backquote", "`", "`", "~", 0, 1),
    key("Digit1", "1", "1", "!", 4, 1), key("Digit2", "2", "2", "@", 8, 1),
    key("Digit3", "3", "3", "#", 12, 1), key("Digit4", "4", "4", "$", 16, 1),
    key("Digit5", "5", "5", "%", 20, 1), key("Digit6", "6", "6", "^", 24, 1),
    key("Digit7", "7", "7", "&", 28, 1), key("Digit8", "8", "8", "*", 32, 1),
    key("Digit9", "9", "9", "(", 36, 1), key("Digit0", "0", "0", ")", 40, 1),
    key("Minus", "-", "-", "_", 44, 1), key("Equal", "=", "=", "+", 48, 1),
    wide("Backspace", "backspace", "Backspace", 52, 8, 1),
    wide("Insert", "insert", "Ins", 62, 4, 1),
    wide("Home", "home", "Home", 66, 4, 1),
    wide("PageUp", "pageup", "PgUp", 70, 4, 1),
    // The top letter row.
    wide("Tab", "tab", "Tab", 0, 6, 2),
    key("KeyQ", "q", "Q", "", 6, 2), key("KeyW", "w", "W", "", 10, 2),
    key("KeyE", "e", "E", "", 14, 2), key("KeyR", "r", "R", "", 18, 2),
    key("KeyT", "t", "T", "", 22, 2), key("KeyY", "y", "Y", "", 26, 2),
    key("KeyU", "u", "U", "", 30, 2), key("KeyI", "i", "I", "", 34, 2),
    key("KeyO", "o", "O", "", 38, 2), key("KeyP", "p", "P", "", 42, 2),
    key("BracketLeft", "[", "[", "{", 46, 2), key("BracketRight", "]", "]", "}", 50, 2),
    Cap { w: 6, ..key("Backslash", "\\", "\\", "|", 54, 2) },
    wide("Delete", "delete", "Del", 62, 4, 2),
    wide("End", "end", "End", 66, 4, 2),
    wide("PageDown", "pagedown", "PgDn", 70, 4, 2),
    // The home row.
    wide("CapsLock", "capslock", "Caps Lock", 0, 7, 3),
    key("KeyA", "a", "A", "", 7, 3), key("KeyS", "s", "S", "", 11, 3),
    key("KeyD", "d", "D", "", 15, 3), key("KeyF", "f", "F", "", 19, 3),
    key("KeyG", "g", "G", "", 23, 3), key("KeyH", "h", "H", "", 27, 3),
    key("KeyJ", "j", "J", "", 31, 3), key("KeyK", "k", "K", "", 35, 3),
    key("KeyL", "l", "L", "", 39, 3),
    key("Semicolon", ";", ";", ":", 43, 3), key("Quote", "'", "'", "\"", 47, 3),
    wide("Enter", "enter", "Enter", 51, 9, 3),
    // The bottom letter row, and the up arrow under End.
    modifier("ShiftLeft", "Shift", 0, 9, 4, Modifiers::SHIFT),
    key("KeyZ", "z", "Z", "", 9, 4), key("KeyX", "x", "X", "", 13, 4),
    key("KeyC", "c", "C", "", 17, 4), key("KeyV", "v", "V", "", 21, 4),
    key("KeyB", "b", "B", "", 25, 4), key("KeyN", "n", "N", "", 29, 4),
    key("KeyM", "m", "M", "", 33, 4),
    key("Comma", ",", ",", "<", 37, 4), key("Period", ".", ".", ">", 41, 4),
    key("Slash", "/", "/", "?", 45, 4),
    modifier("ShiftRight", "Shift", 49, 11, 4, Modifiers::SHIFT),
    wide("ArrowUp", "up", "↑", 66, 4, 4),
    // The space row, and the other arrows.
    modifier("ControlLeft", "Ctrl", 0, 5, 5, Modifiers::CONTROL),
    modifier("MetaLeft", "Super", 5, 5, 5, Modifiers::META),
    modifier("AltLeft", "Alt", 10, 5, 5, Modifiers::ALT),
    wide("Space", "space", "", 15, 25, 5),
    modifier("AltRight", "Alt", 40, 5, 5, Modifiers::ALT),
    modifier("MetaRight", "Super", 45, 5, 5, Modifiers::META),
    wide("ContextMenu", "menu", "Menu", 50, 5, 5),
    modifier("ControlRight", "Ctrl", 55, 5, 5, Modifiers::CONTROL),
    wide("ArrowLeft", "left", "←", 62, 4, 5),
    wide("ArrowDown", "down", "↓", 66, 4, 5),
    wide("ArrowRight", "right", "→", 70, 4, 5),
];

/// The key with this code.
pub fn cap(code: &str) -> Option<&'static Cap> {
    CAPS.iter().find(|cap| cap.code == code)
}

/// The code a binding written by hand means by `token`.
pub fn code_of_token(token: &str) -> Option<&'static str> {
    CAPS.iter()
        .find(|cap| !cap.token.is_empty() && cap.token == token)
        .map(|cap| cap.code)
}

/// How a key is named in a keycap chip and in words: `K`, `PgDn`, `Space`, `Up`.
pub fn name(code: &str) -> &'static str {
    match code {
        "Space" => "Space",
        "ArrowUp" => "Up",
        "ArrowDown" => "Down",
        "ArrowLeft" => "Left",
        "ArrowRight" => "Right",
        _ => cap(code).map_or("?", |cap| cap.label),
    }
}

/// Which key a press was, by position.
///
/// A desktop reports where the key is ([`PhysicalKey`]) and that is what is used. Some input
/// paths report only what the key means, so the meaning is mapped back to the key that types
/// it on a US layout, with or without Shift (`%` is the 5 key).
pub fn code_of(event: &KeyEvent) -> Option<&'static str> {
    if let PhysicalKey::Code(code) = &event.physical
        && let Some(cap) = cap(code.as_str())
    {
        return Some(cap.code);
    }
    let right = event.location == KeyLocation::Right;
    let side = |left: &'static str, other: &'static str| Some(if right { other } else { left });
    match &event.key_without_modifiers {
        Key::Named(NamedKey::Control) => side("ControlLeft", "ControlRight"),
        Key::Named(NamedKey::Shift) => side("ShiftLeft", "ShiftRight"),
        Key::Named(NamedKey::Alt | NamedKey::AltGraph) => side("AltLeft", "AltRight"),
        Key::Named(NamedKey::Meta | NamedKey::Super) => side("MetaLeft", "MetaRight"),
        Key::Named(NamedKey::Space) => Some("Space"),
        Key::Named(named) => cap(named.as_str()).map(|cap| cap.code),
        Key::Character(text) if text.chars().count() == 1 => {
            let typed = text.to_lowercase();
            CAPS.iter()
                .find(|cap| cap.upper == typed || cap.token == typed)
                .map(|cap| cap.code)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_board_is_seventy_four_quarter_units_wide() {
        assert_eq!(CAPS.iter().map(|c| c.x + c.w).max(), Some(74));
    }

    #[test]
    fn every_row_of_the_main_block_is_fifteen_units() {
        for row in 0..=5 {
            let end = CAPS
                .iter()
                .filter(|c| c.row == row && c.x < 60)
                .map(|c| c.x + c.w)
                .max();
            assert_eq!(end, Some(60), "row {row}");
        }
    }

    #[test]
    fn shifted_symbols_find_their_key() {
        assert_eq!(code_of(&KeyEvent::character("%")), Some("Digit5"));
        assert_eq!(code_of(&KeyEvent::character("K")), Some("KeyK"));
        assert_eq!(code_of(&KeyEvent::character("/")), Some("Slash"));
    }
}
