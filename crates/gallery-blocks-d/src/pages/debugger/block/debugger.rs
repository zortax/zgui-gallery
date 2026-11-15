use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::Orientation;

use super::bottom_panel::BottomPanelProps;
use super::editor_pane::EditorPaneProps;
use super::keys::debug_key;
use super::session::Session;
use super::side_bar::SideBarProps;
use super::status_bar::StatusBarProps;
use super::toolbar::ToolbarProps;

/// A debugger in the manner of VS Code's Run and Debug view: the program's source with its
/// breakpoints and the line it stands on, the variables, watches, call stack and breakpoints
/// beside it, and the debug console below.
#[component]
pub fn Debugger() -> impl IntoView {
    install_stylesheet("block-debugger", include_str!("block.css"));
    let session = Session::new();

    // F5, F10, F11 and the rest work wherever the focus is, also before anything has it: a
    // window shortcut routes keys nothing else took to this element for as long as it is held.
    let root = NodeRef::new();
    let shortcut = RenderEffect::new(move |previous: Option<Option<WindowShortcut>>| {
        drop(previous);
        root.get();
        root.window_shortcut()
    });
    on_cleanup_local(move || drop(shortcut));
    let live = move || session.live().then(|| "true".to_owned());

    view! {
        column(
            node_ref = root,
            class = "dbg",
            attr:data-live = live,
            on:key_down = move |ev| {
                if debug_key(session, &ev.key, ev.modifiers) {
                    ev.prevent_default();
                    ev.stop_propagation();
                }
            }
        ) {
            Toolbar(session = session)
            ResizablePanelGroup(direction = Orientation::Horizontal, label = "Debugger", class = "dbg__body") {
                ResizablePanel(default_size = 31.0, min_size = 24.0, max_size = 45.0, label = "Run and debug") {
                    SideBar(session = session)
                }
                ResizableHandle(label = "Resize the side bar")
                ResizablePanel(default_size = 69.0, min_size = 50.0, label = "Source and console") {
                    ResizablePanelGroup(direction = Orientation::Vertical, label = "Source and console", class = "dbg__work") {
                        ResizablePanel(default_size = 64.0, min_size = 40.0, label = "Source") {
                            EditorPane(session = session)
                        }
                        ResizableHandle(label = "Resize the panel")
                        ResizablePanel(default_size = 36.0, min_size = 20.0, max_size = 56.0, label = "Panel") {
                            BottomPanel(session = session)
                        }
                    }
                }
            }
            StatusBar(session = session)
        }
    }
}
