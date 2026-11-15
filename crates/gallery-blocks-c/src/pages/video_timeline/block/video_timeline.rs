use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};

use super::app_bar::AppBarProps;
use super::bin_ghost::BinGhostProps;
use super::editor::Editor;
use super::inspector::InspectorProps;
use super::keys;
use super::media_bin::MediaBinProps;
use super::status_bar::StatusBarProps;
use super::timeline::TimelineProps;
use super::viewer::ViewerProps;

/// A video editor's edit page in the shape of Resolve or Premiere: the media bin, the program
/// viewer and the inspector across the top, the multi-track timeline below, and a status line.
#[component]
pub fn VideoTimeline() -> impl IntoView {
    install_stylesheet("block-video-timeline", include_str!("block.css"));
    let editor = Editor::new();
    // The timeline opens zoomed to fit, once the lanes have a width.
    let fitted = StoredValue::new_local(false);
    let fit = RenderEffect::new(move |_| {
        if editor.width.get() > 1.0 && !fitted.get_value() {
            fitted.set_value(true);
            editor.fit();
        }
    });

    // The keys reach the editor from anywhere inside it, and from the window while nothing
    // has focus.
    let root = editor.root;
    let shortcut = StoredValue::new_local(None);
    let register = RenderEffect::new(move |_| {
        if root.get().is_some() {
            shortcut.set_value(root.window_shortcut());
        }
    });
    on_cleanup_local(move || {
        drop(register);
        drop(fit);
        editor.stop();
    });

    view! {
        column(node_ref = root, class = "vt", on:key_down = move |ev| keys::key_down(editor, ev)) {
            AppBar(editor = editor)
            row(class = "vt__top") {
                MediaBin(editor = editor)
                Viewer(editor = editor)
                Inspector(editor = editor)
            }
            Timeline(editor = editor)
            StatusBar(editor = editor)
            BinGhost(editor = editor)
        }
    }
}
