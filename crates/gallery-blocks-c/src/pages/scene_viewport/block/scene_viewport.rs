use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};

use super::editor::Editor;
use super::history_panel::HistoryPanelProps;
use super::keys;
use super::outliner::OutlinerProps;
use super::properties::PropertiesProps;
use super::status_bar::StatusBarProps;
use super::toolbar::ToolbarProps;
use super::viewport::ViewportProps;

/// A 3D editor in the shape of Blender: a toolbar along the top, the outliner and the undo
/// history on the left, the viewport the shader paints in the middle, the properties of what is
/// picked on the right and a status line.
#[component]
pub fn SceneViewport() -> impl IntoView {
    install_stylesheet("block-scene-viewport", include_str!("block.css"));
    let root = NodeRef::new();
    // The stage is measured, so a drag can pan by the right amount and a click can find its ray.
    let stage = NodeRef::new();
    let measured = stage.observe_content_size();
    let viewport = Signal::derive_local(move || {
        let size = measured.get();
        let scale = f64::from(stage.scale()).max(0.01);
        (
            f64::from(size.width.0) / scale,
            f64::from(size.height.0) / scale,
        )
    });
    let editor = Editor::new(viewport);

    // The keys reach the editor from anywhere inside it, and from the window while nothing has
    // focus.
    let shortcut = StoredValue::new_local(None);
    let register = RenderEffect::new(move |_| {
        if root.get().is_some() {
            shortcut.set_value(root.window_shortcut());
        }
    });
    on_cleanup_local(move || drop(register));

    view! {
        column(node_ref = root, class = "sv", on:key_down = move |ev| keys::key_down(editor, ev)) {
            Toolbar(editor = editor)
            row(class = "sv__body") {
                column(class = "sv-side") {
                    Outliner(editor = editor)
                    HistoryPanel(editor = editor)
                }
                Viewport(editor = editor, stage = stage)
                Properties(editor = editor)
            }
            StatusBar(editor = editor)
        }
    }
}
