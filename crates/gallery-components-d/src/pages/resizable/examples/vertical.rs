use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::Orientation;

#[component]
pub fn ResizableVertical() -> impl IntoView {
    install_stylesheet("example-resizable-vertical", include_str!("vertical.css"));

    view! {
        box(class = "resizable-vertical") {
            ResizablePanelGroup(direction = Orientation::Vertical, label = "Page") {
                ResizablePanel(default_size = 25.0, min_size = 15.0) {
                    column(class = "resizable-vertical__pane") { text {"Header"} }
                }
                ResizableHandle(label = "Resize header")
                ResizablePanel(default_size = 75.0) {
                    column(class = "resizable-vertical__pane") { text {"Content"} }
                }
            }
        }
    }
}
