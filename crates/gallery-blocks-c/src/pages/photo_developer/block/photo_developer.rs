use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};

use super::darkroom::Darkroom;
use super::filmstrip::FilmstripProps;
use super::inspector::InspectorProps;
use super::keys;
use super::left_panel::LeftPanelProps;
use super::status_bar::StatusBarProps;
use super::toolbar::ToolbarProps;
use super::viewer::ViewerProps;

/// A raw developer in the shape of Lightroom's Develop module: the navigator and history on
/// the left, the photo in the middle, the histogram and the develop panels on the right, the
/// filmstrip along the bottom.
#[component]
pub fn PhotoDeveloper() -> impl IntoView {
    install_stylesheet("block-photo-developer", include_str!("block.css"));
    let root = NodeRef::new();
    // The viewer is measured, and the photo is placed from what it measures.
    let viewer = NodeRef::new();
    let measured = viewer.observe_content_size();
    let viewport = Signal::derive_local(move || {
        let size = measured.get();
        let scale = f64::from(viewer.scale()).max(0.01);
        (
            f64::from(size.width.0) / scale,
            f64::from(size.height.0) / scale,
        )
    });
    let room = Darkroom::new(viewport);

    // The keys reach the developer from anywhere inside it, and from the window while nothing
    // has focus.
    let shortcut = StoredValue::new_local(None);
    let register = RenderEffect::new(move |_| {
        if root.get().is_some() {
            shortcut.set_value(root.window_shortcut());
        }
    });
    on_cleanup_local(move || drop(register));

    view! {
        column(
            node_ref = root,
            class = "pd",
            on:key_down = move |ev| keys::handle(room, ev)
        ) {
            Toolbar(room = room)
            row(class = "pd__body") {
                LeftPanel(room = room)
                Viewer(room = room, node = viewer)
                Inspector(room = room)
            }
            Filmstrip(room = room)
            StatusBar(room = room)
        }
    }
}
