use zgui::prelude::*;

use super::camera::View;
use super::editor::Editor;
use super::model::Pick;

/// The editor's keys. The number keys are the number pad's views, as in Blender: 1 front, 3 right,
/// 7 top, with Ctrl the opposite side, and 5 switches between perspective and orthographic. A
/// focused text field keeps the keys it uses itself.
pub fn key_down(editor: Editor, ev: &mut EventCx<'_, events::KeyDown>) {
    if zgui::view::focus_is_text_entry() {
        return;
    }
    let control = ev.modifiers.control();
    let shift = ev.modifiers.shift();
    let handled = match &ev.key {
        Key::Named(NamedKey::Home) => {
            editor.frame_all();
            true
        }
        Key::Named(NamedKey::Delete) => {
            editor.delete_selected();
            true
        }
        Key::Named(NamedKey::Escape) => {
            editor.select(Pick::Nothing);
            true
        }
        Key::Named(NamedKey::F2) => match editor.pick.get_untracked() {
            Pick::Object(id) => {
                editor.renaming.set(Some(id));
                true
            }
            _ => false,
        },
        _ => {
            let Key::Character(c) = &ev.key_without_modifiers else {
                return;
            };
            let c = c.as_str().to_lowercase();
            match (c.as_str(), control, shift) {
                ("1", ctrl, _) => {
                    editor.view(if ctrl { View::Back } else { View::Front });
                    true
                }
                ("3", ctrl, _) => {
                    editor.view(if ctrl { View::Left } else { View::Right });
                    true
                }
                ("7", ctrl, _) => {
                    editor.view(if ctrl { View::Bottom } else { View::Top });
                    true
                }
                ("5", false, _) => {
                    editor.toggle_ortho();
                    true
                }
                ("z", true, false) => {
                    editor.undo();
                    true
                }
                ("z", true, true) | ("y", true, _) => {
                    editor.redo();
                    true
                }
                ("d", true, _) => {
                    editor.duplicate_selected();
                    true
                }
                ("x", false, false) => {
                    editor.delete_selected();
                    true
                }
                ("h", false, false) => match editor.selected_id_untracked() {
                    Some(id) => {
                        editor.toggle_visible(id);
                        true
                    }
                    None => false,
                },
                ("f", false, false) => {
                    editor.frame_selected();
                    true
                }
                _ => false,
            }
        }
    };
    if handled {
        ev.prevent_default();
        ev.stop_propagation();
    }
}
