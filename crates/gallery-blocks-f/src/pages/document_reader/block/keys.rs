use zgui::prelude::*;

use super::geometry::Zoom;
use super::reader::{Reader, Tool};

/// The reader's shortcuts. They work from anywhere in the block, also before anything has the
/// focus, through a window shortcut on the block's root.
///
/// Ctrl+F finds, F3 and Shift+F3 step through the matches. Ctrl with plus or minus zooms, Ctrl+0
/// shows the pages at their actual size, Ctrl+8 fits the width and Ctrl+9 the whole page. Ctrl+R
/// turns the pages clockwise and Ctrl+Shift+R back. F5 presents, F9 shows or hides the sidebar.
/// Alt with the left or right arrow goes a page back or on. Delete removes the selected
/// annotation and Escape lets it go, or puts the hand back in place of another tool.
pub fn on_key(reader: Reader, ev: &mut EventCx<'_, events::KeyDown>) {
    if reader.presenting.get_untracked().is_some() {
        return;
    }
    let typing = focus_is_text_entry();
    let (command, shift) = (ev.modifiers.primary(), ev.modifiers.shift());
    match &ev.key {
        Key::Character(text) if command => match text.to_ascii_lowercase().as_str() {
            "f" => reader.open_search(),
            "=" | "+" => reader.zoom_step(true),
            "-" => reader.zoom_step(false),
            "0" => reader.set_zoom(Zoom::Scale(1.0), None),
            "8" => reader.set_zoom(Zoom::FitWidth, None),
            "9" => reader.set_zoom(Zoom::FitPage, None),
            "r" => reader.rotate(!shift),
            _ => return,
        },
        Key::Named(NamedKey::F3) => reader.step_hit(!shift),
        Key::Named(NamedKey::F5) => reader.present(),
        Key::Named(NamedKey::F9) => reader.sidebar.update(|on| *on = !*on),
        Key::Named(NamedKey::ArrowLeft) if ev.modifiers.alt() => reader.step_page(-1),
        Key::Named(NamedKey::ArrowRight) if ev.modifiers.alt() => reader.step_page(1),
        Key::Named(NamedKey::Delete | NamedKey::Backspace) if !typing => {
            let Some(id) = reader.selected.get_untracked() else {
                return;
            };
            reader.delete_annotation(id);
        }
        Key::Named(NamedKey::Escape) if !typing => {
            if reader.tool.get_untracked() != Tool::Hand {
                reader.tool.set(Tool::Hand);
            } else if reader.selected.get_untracked().is_some() {
                reader.selected.set(None);
            } else {
                return;
            }
        }
        _ => return,
    }
    ev.prevent_default();
    ev.stop_propagation();
}

/// The keys while presenting: the arrows, Page Up and Page Down, Space and Backspace move a
/// page, Home and End go to the first and the last, and Escape stops.
pub fn on_present_key(reader: Reader, ev: &mut EventCx<'_, events::KeyDown>) {
    match &ev.key {
        Key::Named(
            NamedKey::ArrowRight | NamedKey::ArrowDown | NamedKey::PageDown | NamedKey::Space,
        ) => reader.present_step(1),
        Key::Named(
            NamedKey::ArrowLeft | NamedKey::ArrowUp | NamedKey::PageUp | NamedKey::Backspace,
        ) => reader.present_step(-1),
        Key::Named(NamedKey::Home) => reader.present_at(0),
        Key::Named(NamedKey::End) => reader.present_at(usize::MAX),
        Key::Named(NamedKey::Escape | NamedKey::F5) => reader.stop_presenting(),
        _ => return,
    }
    ev.prevent_default();
    ev.stop_propagation();
}
