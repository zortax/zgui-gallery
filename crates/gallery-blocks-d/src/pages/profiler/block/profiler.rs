use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};

use super::bottom_panel::BottomPanelProps;
use super::frame_strip::FrameStripProps;
use super::session::Session;
use super::status_bar::StatusBarProps;
use super::timeline::TimelineProps;
use super::toolbar::ToolbarProps;

/// A frame profiler open on a capture of a zgui app: frame times on top, the threads' flame
/// charts in the middle, statistics, a flame graph and the selected span below.
#[component]
pub fn Profiler() -> impl IntoView {
    install_stylesheet("block-profiler", include_str!("block.css"));
    let session = Session::new();

    // Ctrl+F reaches the find field from anywhere, also before anything has focus: a window
    // shortcut routes the key to this element for as long as the registration is held.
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
            class = "prof",
            on:key_down = move |ev| {
                let find = ev.modifiers.control()
                    && ev.key.as_str().is_some_and(|key| key.eq_ignore_ascii_case("f"));
                if find {
                    session.find_field.focus();
                    ev.prevent_default();
                    ev.stop_propagation();
                }
            }
        ) {
            Toolbar(session = session)
            FrameStrip(session = session)
            Timeline(session = session)
            BottomPanel(session = session)
            StatusBar()
        }
    }
}
