use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};

use super::doc::HexDoc;
use super::goto_dialog::GotoDialogProps;
use super::hex_grid::HexGridProps;
use super::inspector::InspectorProps;
use super::status_bar::StatusBarProps;
use super::structure_tree::StructureTreeProps;
use super::toolbar::ToolbarProps;

/// A hex editor open on a PNG file: the structure on the left, the bytes in the middle, their
/// values on the right.
#[component]
pub fn HexEditor() -> impl IntoView {
    install_stylesheet("block-hex-editor", include_str!("block.css"));
    let doc = HexDoc::new();

    // Ctrl+G and Ctrl+F work from anywhere in the editor, and also before anything in the
    // window has focus: a window shortcut routes those keys to this element. The registration
    // is renewed whenever the element is bound, and dropped with the component.
    let root = NodeRef::new();
    let shortcut = RenderEffect::new(move |previous: Option<Option<WindowShortcut>>| {
        drop(previous);
        root.get();
        root.window_shortcut()
    });
    on_cleanup_local(move || drop(shortcut));

    view! {
        column(
            node_ref = root,
            class = "hexed",
            attr:data-bands = move || (!doc.bands.get()).then(|| "off".to_owned()),
            on:key_down = move |ev| {
                if !ev.modifiers.control() {
                    return;
                }
                match ev.key.as_str().map(str::to_ascii_lowercase).as_deref() {
                    Some("g") => doc.goto_open.set(true),
                    Some("f") => doc.find_field.focus(),
                    _ => return,
                }
                ev.prevent_default();
                ev.stop_propagation();
            },
            on:pointer_up = move |_| doc.dragging.set(false),
            on:pointer_leave = move |_| doc.dragging.set(false)
        ) {
            Toolbar(doc = doc)
            row(class = "hexed__body") {
                StructureTree(doc = doc)
                column(class = "hexed__main") {
                    HexGrid(doc = doc)
                    Inspector(doc = doc)
                }
            }
            StatusBar(doc = doc)
            GotoDialog(doc = doc)
        }
    }
}
