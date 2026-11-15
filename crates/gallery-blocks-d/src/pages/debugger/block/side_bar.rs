use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::Orientation;

use super::breakpoint_list::BreakpointListProps;
use super::call_stack::CallStackProps;
use super::session::Session;
use super::variables::VariablesProps;
use super::watch_list::WatchListProps;

/// The Run and Debug side bar: Variables, Watch, Call Stack and Breakpoints, one above the
/// other, each in a pane only the dividers between them resize.
///
/// The track along the top is always there; it moves while the program runs, over the panes'
/// last paused state, which dims rather than empties.
#[component]
pub fn SideBar(session: Session) -> impl IntoView {
    let running = move || session.running().then(|| "true".to_owned());

    view! {
        column(class = "dbg-side", attr:data-running = running) {
            box(class = "dbg-track", a11y:role = {Role::ProgressIndicator}, a11y:label = "Program running") {
                box(class = "dbg-track__bar")
            }
            ResizablePanelGroup(direction = Orientation::Vertical, label = "Run and debug", class = "dbg-side__panes") {
                ResizablePanel(default_size = 40.0, min_size = 16.0, label = "Variables") {
                    Variables(session = session)
                }
                ResizableHandle(label = "Resize Variables and Watch")
                ResizablePanel(default_size = 17.0, min_size = 10.0, label = "Watch") {
                    WatchList(session = session)
                }
                ResizableHandle(label = "Resize Watch and Call Stack")
                ResizablePanel(default_size = 19.0, min_size = 10.0, label = "Call stack") {
                    CallStack(session = session)
                }
                ResizableHandle(label = "Resize Call Stack and Breakpoints")
                ResizablePanel(default_size = 24.0, min_size = 10.0, label = "Breakpoints") {
                    BreakpointList(session = session)
                }
            }
        }
    }
}
