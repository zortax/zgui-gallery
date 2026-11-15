//! The Disk Partitioner block.

mod block;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use block::disk_partitioner::DiskPartitionerProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const FILES: &[SourceFile] = sources![
    "block/disk_partitioner.rs",
    "block/partitioner.rs",
    "block/operations.rs",
    "block/reasons.rs",
    "block/drag.rs",
    "block/drafts.rs",
    "block/edit_drafts.rs",
    "block/apply.rs",
    "block/keys.rs",
    "block/plan.rs",
    "block/geometry.rs",
    "block/steps.rs",
    "block/run.rs",
    "block/header_bar.rs",
    "block/device_list.rs",
    "block/device_row.rs",
    "block/mini_bar.rs",
    "block/toolbar.rs",
    "block/tool_button.rs",
    "block/fs_items.rs",
    "block/device_head.rs",
    "block/workspace.rs",
    "block/partition_map.rs",
    "block/segment.rs",
    "block/edge_handle.rs",
    "block/drag_readout.rs",
    "block/legend.rs",
    "block/part_table.rs",
    "block/table_head.rs",
    "block/table_row.rs",
    "block/part_menu.rs",
    "block/pending_pane.rs",
    "block/pending_row.rs",
    "block/status_bar.rs",
    "block/new_dialog.rs",
    "block/resize_dialog.rs",
    "block/label_dialog.rs",
    "block/size_field.rs",
    "block/strip.rs",
    "block/hint_line.rs",
    "block/confirm_dialog.rs",
    "block/progress_dialog.rs",
    "block/log_view.rs",
    "block/active_item.rs",
    "block/format.rs",
    "block/model.rs",
    "block/fs.rs",
    "block/data.rs",
    "block/block.css",
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Disk Partitioner",
            lead = "A partition editor: a proportional bar per disk with draggable boundaries, \
                    partition operations and a queue of pending changes that Apply runs.",
            trail = vec!["Blocks", "System"],
            wide = true
        ) {
            Example(files = FILES, center = false, padded = false, height = "780px") {
                DiskPartitioner()
            }
            Section(title = "Built with") {
                row(class = "doc-row") {
                    PageLink(to = "dialog") {"Dialog"}
                    PageLink(to = "alert-dialog") {"Alert Dialog"}
                    PageLink(to = "context-menu") {"Context Menu"}
                    PageLink(to = "dropdown-menu") {"Dropdown Menu"}
                    PageLink(to = "slider") {"Slider"}
                    PageLink(to = "input-group") {"Input Group"}
                    PageLink(to = "select") {"Select"}
                    PageLink(to = "progress") {"Progress"}
                    PageLink(to = "tooltip") {"Tooltip"}
                    PageLink(to = "toast") {"Toast"}
                    PageLink(to = "button") {"Button"}
                }
                Prose(text = "Operations are queued until Apply. A `Memo` folds the queue over \
                    the partitions, and the bar, table and status bar all show that preview.")
            }
        }
    }
}
