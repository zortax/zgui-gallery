use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn ResizableWithHandle() -> impl IntoView {
    install_stylesheet("example-resizable-handle", include_str!("handle.css"));

    view! {
        box(class = "resizable-handle") {
            ResizablePanelGroup(label = "Sidebar and content") {
                ResizablePanel(default_size = 25.0, min_size = 15.0, max_size = 50.0) {
                    column(class = "resizable-handle__pane") { text {"Sidebar"} }
                }
                // A visible grip says the divider can be dragged.
                ResizableHandle(with_handle = true, label = "Resize sidebar")
                ResizablePanel(default_size = 75.0) {
                    column(class = "resizable-handle__pane") { text {"Content"} }
                }
            }
        }
    }
}
