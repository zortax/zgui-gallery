use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::Orientation;

use super::consoles::ConsolesProps;
use super::explorer::ExplorerProps;
use super::results::ResultsProps;
use super::status_bar::StatusBarProps;
use super::toolbar::ToolbarProps;
use super::workbench::Workbench;

/// A database client: the explorer on the left, query consoles over the results on the right,
/// a toolbar above and a status bar below.
///
/// Every pane is a fixed share of the frame that only its divider changes, and everything that
/// varies — the rows, the messages, the plan, the tree — scrolls inside its own pane.
#[component]
pub fn SqlWorkbench() -> impl IntoView {
    install_stylesheet("block-sql-workbench", include_str!("block.css"));
    let bench = Workbench::new();
    let running = move || bench.runner.is_running().then(|| "true".to_owned());

    view! {
        column(class = "sqlw", attr:data-running = running) {
            Toolbar(bench = bench)
            ResizablePanelGroup(direction = Orientation::Horizontal, label = "Explorer and workspace", class = "sqlw__split") {
                ResizablePanel(default_size = 27.0, min_size = 18.0, max_size = 42.0, label = "Database explorer") {
                    Explorer(bench = bench)
                }
                ResizableHandle(label = "Resize the explorer")
                ResizablePanel(default_size = 73.0, min_size = 50.0, label = "Workspace") {
                    ResizablePanelGroup(direction = Orientation::Vertical, label = "Console and results", class = "sqlw__work") {
                        ResizablePanel(default_size = 44.0, min_size = 22.0, label = "Console") {
                            Consoles(bench = bench)
                        }
                        ResizableHandle(label = "Resize the results")
                        ResizablePanel(default_size = 56.0, min_size = 26.0, label = "Results") {
                            Results(bench = bench)
                        }
                    }
                }
            }
            StatusBar(bench = bench)
        }
    }
}
