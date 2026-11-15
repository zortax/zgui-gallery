use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::Orientation;

use super::keys::client_key;
use super::request_bar::RequestBarProps;
use super::request_panels::RequestPanelsProps;
use super::request_tabs::RequestTabsProps;
use super::response_pane::ResponsePaneProps;
use super::sidebar::SidebarProps;
use super::status_bar::StatusBarProps;
use super::workspace::Workspace;

/// An HTTP client in the manner of Insomnia and Postman: the collection on the left, the
/// request being edited over its response on the right, and a status bar below.
///
/// Every pane is a fixed share of the frame that only its divider changes, and everything that
/// varies — the tree, the grids, the bodies, the headers — scrolls inside its own pane.
#[component]
pub fn ApiClient() -> impl IntoView {
    install_stylesheet("block-api-client", include_str!("block.css"));
    let ws = Workspace::new();

    // Ctrl+Enter and Ctrl+S work wherever the focus is, also before anything has it: a window
    // shortcut routes keys nothing else took to this element for as long as it is held.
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
            class = "apic",
            on:key_down = move |ev| {
                if client_key(ws, &ev.key, ev.modifiers) {
                    ev.prevent_default();
                    ev.stop_propagation();
                }
            }
        ) {
            ResizablePanelGroup(direction = Orientation::Horizontal, label = "Collection and request", class = "apic__split") {
                ResizablePanel(default_size = 23.0, min_size = 18.0, max_size = 38.0, label = "Collection") {
                    Sidebar(ws = ws)
                }
                ResizableHandle(label = "Resize the sidebar")
                ResizablePanel(default_size = 77.0, min_size = 55.0, label = "Request and response") {
                    column(class = "apic-main") {
                        RequestTabs(ws = ws)
                        RequestBar(ws = ws)
                        ResizablePanelGroup(direction = Orientation::Vertical, label = "Request and response", class = "apic__work") {
                            ResizablePanel(default_size = 44.0, min_size = 26.0, label = "Request") {
                                RequestPanels(ws = ws)
                            }
                            ResizableHandle(label = "Resize the response")
                            ResizablePanel(default_size = 56.0, min_size = 30.0, label = "Response") {
                                ResponsePane(ws = ws)
                            }
                        }
                    }
                }
            }
            StatusBar(ws = ws)
        }
    }
}
