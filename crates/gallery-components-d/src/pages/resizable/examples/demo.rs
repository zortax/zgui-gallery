use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::Orientation;

#[component]
pub fn ResizableDemo() -> impl IntoView {
    install_stylesheet("example-resizable-demo", include_str!("demo.css"));

    view! {
        box(class = "resizable-demo") {
            ResizablePanelGroup(label = "Layout") {
                ResizablePanel(default_size = 50.0) {
                    column(class = "resizable-demo__pane") { text {"One"} }
                }
                ResizableHandle(label = "Resize One")
                ResizablePanel(default_size = 50.0) {
                    // Groups nest: this panel is split the other way.
                    ResizablePanelGroup(direction = Orientation::Vertical) {
                        ResizablePanel(default_size = 25.0) {
                            column(class = "resizable-demo__pane") { text {"Two"} }
                        }
                        ResizableHandle(label = "Resize Two")
                        ResizablePanel(default_size = 75.0) {
                            column(class = "resizable-demo__pane") { text {"Three"} }
                        }
                    }
                }
            }
        }
    }
}
