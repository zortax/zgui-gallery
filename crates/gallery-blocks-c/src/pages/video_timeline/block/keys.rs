use zgui::prelude::*;

use super::data::FPS;
use super::editor::Editor;
use super::kinds::Tool;

/// The editor's keys, as in most editors. A focused text field keeps the keys it types with,
/// and a focused button keeps Space; Space plays while the lanes or nothing has focus.
pub fn key_down(editor: Editor, ev: &mut EventCx<'_, events::KeyDown>) {
    if zgui::view::focus_is_text_entry() {
        return;
    }
    let control = ev.modifiers.control();
    let shift = ev.modifiers.shift();
    let alt = ev.modifiers.alt();
    // A control of the editor's own that has focus, other than the lanes, keeps Space. With
    // nothing focused, the key comes from the window, from outside the editor.
    let control_focused = ev.target != ev.current
        && editor.root.contains(ev.target)
        && editor.lanes_node.get() != Some(ev.target);
    let handled = match &ev.key {
        Key::Named(NamedKey::Space) if control_focused => false,
        Key::Named(NamedKey::Space) => {
            editor.toggle_play();
            true
        }
        Key::Named(NamedKey::ArrowLeft) => {
            editor.step(if shift { -FPS } else { -1 });
            true
        }
        Key::Named(NamedKey::ArrowRight) => {
            editor.step(if shift { FPS } else { 1 });
            true
        }
        Key::Named(NamedKey::ArrowUp) => {
            editor.seek_edit(false);
            true
        }
        Key::Named(NamedKey::ArrowDown) => {
            editor.seek_edit(true);
            true
        }
        Key::Named(NamedKey::Home) => {
            editor.go_to_start();
            true
        }
        Key::Named(NamedKey::End) => {
            editor.go_to_end();
            true
        }
        Key::Named(NamedKey::Delete | NamedKey::Backspace) => {
            editor.delete_selected(shift);
            true
        }
        Key::Named(NamedKey::Escape) => {
            if !editor.cancel() {
                editor.select(None);
            }
            true
        }
        _ => {
            let Key::Character(c) = &ev.key_without_modifiers else {
                return;
            };
            let c = c.as_str().to_lowercase();
            if control {
                command(editor, &c, shift)
            } else if alt {
                c == "x" && {
                    editor.clear_marks();
                    true
                }
            } else {
                letter(editor, &c, shift)
            }
        }
    };
    if handled {
        ev.prevent_default();
        ev.stop_propagation();
    }
}

/// Ctrl with a key.
fn command(editor: Editor, c: &str, shift: bool) -> bool {
    match c {
        "z" if shift => editor.redo(),
        "z" => editor.undo(),
        "y" => editor.redo(),
        "b" => editor.split_at_playhead(),
        "=" | "+" => editor.zoom_by(1.5, None),
        "-" => editor.zoom_by(1.0 / 1.5, None),
        _ => return false,
    }
    true
}

/// A key on its own.
fn letter(editor: Editor, c: &str, shift: bool) -> bool {
    match c {
        "j" => editor.shuttle(false),
        "k" => editor.stop(),
        "l" => editor.shuttle(true),
        "i" => editor.mark_in(),
        "o" => editor.mark_out(),
        "a" | "v" => editor.set_tool(Tool::Select),
        "b" => editor.set_tool(Tool::Razor),
        "n" => editor.snapping.update(|on| *on = !*on),
        "z" if shift => editor.fit(),
        _ => return false,
    }
    true
}
