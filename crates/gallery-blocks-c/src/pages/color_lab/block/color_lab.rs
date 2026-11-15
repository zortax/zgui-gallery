use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};

use super::inspector_pane::InspectorPaneProps;
use super::lab::Lab;
use super::library_pane::LibraryPaneProps;
use super::picker_pane::PickerPaneProps;
use super::status_bar::StatusBarProps;
use super::toolbar::ToolbarProps;

/// A colour picker in the shape of a tool window: the library on the left, the plane in the
/// middle, the channels and the contrast checker on the right.
#[component]
pub fn ColorLab() -> impl IntoView {
    install_stylesheet("block-color-lab", include_str!("block.css"));
    let lab = Lab::new();
    let root = NodeRef::new();

    // Ctrl+Z, Ctrl+Shift+Z and Ctrl+C reach the lab from anywhere inside it, and from the
    // window while nothing has focus. A text field keeps them for its own undo and copy.
    let shortcuts = move |ev: &mut EventCx<'_, events::KeyDown>| {
        if !ev.modifiers.control() || zgui::view::focus_is_text_entry() {
            return;
        }
        let Key::Character(c) = &ev.key else { return };
        match (c.to_lowercase().as_str(), ev.modifiers.shift()) {
            ("z", false) => lab.undo(),
            ("z", true) | ("y", _) => lab.redo(),
            ("c", _) => lab.copy(lab.paint.get_untracked(), lab.format.get_untracked()),
            _ => return,
        }
        ev.prevent_default();
        ev.stop_propagation();
    };
    let shortcut = StoredValue::new_local(None);
    let register = RenderEffect::new(move |_| {
        if root.get().is_some() {
            shortcut.set_value(root.window_shortcut());
        }
    });
    on_cleanup_local(move || drop(register));

    view! {
        column(node_ref = root, class = "lab", on:key_down = shortcuts) {
            Toolbar(lab = lab)
            row(class = "lab__body") {
                LibraryPane(lab = lab)
                PickerPane(lab = lab)
                InspectorPane(lab = lab)
            }
            StatusBar(lab = lab)
        }
    }
}
