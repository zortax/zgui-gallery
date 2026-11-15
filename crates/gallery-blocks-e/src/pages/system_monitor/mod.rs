//! The System Monitor block.

mod block;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use block::system_monitor::SystemMonitorProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const FILES: &[SourceFile] = sources![
    "block/system_monitor.rs",
    "block/monitor.rs",
    "block/lifecycle.rs",
    "block/readings.rs",
    "block/live.rs",
    "block/live_machine.rs",
    "block/columns.rs",
    "block/ordering.rs",
    "block/format.rs",
    "block/header_bar.rs",
    "block/status_bar.rs",
    "block/processes_view.rs",
    "block/process_toolbar.rs",
    "block/process_table.rs",
    "block/table_header.rs",
    "block/sort_header.rs",
    "block/process_row.rs",
    "block/process_menu.rs",
    "block/process_details.rs",
    "block/state_chip.rs",
    "block/detail_fact.rs",
    "block/process_actions.rs",
    "block/end_process_dialog.rs",
    "block/resources_view.rs",
    "block/cpu_card.rs",
    "block/core_graph.rs",
    "block/memory_card.rs",
    "block/network_card.rs",
    "block/card_head.rs",
    "block/history_graph.rs",
    "block/trace.rs",
    "block/readout.rs",
    "block/file_systems_view.rs",
    "block/mount_row.rs",
    "block/disk_activity.rs",
    "block/data.rs",
    "block/block.css",
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "System Monitor",
            lead = "A live process table, per-CPU history graphs, memory, network and file \
                    systems.",
            trail = vec!["Blocks", "System"],
            wide = true
        ) {
            Example(files = FILES, center = false, padded = false, height = "760px") {
                SystemMonitor()
            }
            Section(title = "Built with") {
                row(class = "doc-row") {
                    PageLink(to = "tabs") {"Tabs"}
                    PageLink(to = "alert-dialog") {"Alert Dialog"}
                    PageLink(to = "context-menu") {"Context Menu"}
                    PageLink(to = "input-group") {"Input Group"}
                    PageLink(to = "toggle") {"Toggle"}
                    PageLink(to = "button") {"Button"}
                    PageLink(to = "progress") {"Progress"}
                    PageLink(to = "toast") {"Toast"}
                }
                Prose(text = "Rows are placed with a transitioned `translateY`, so re-sorting \
                    slides them instead of rebuilding the table. The history graphs are canvases \
                    that a keyframe animation scrolls by one sample per second.")
            }
        }
    }
}
