use zgui::prelude::*;
use zgui::{component, view};

use super::confirm_dialog::ConfirmDialogProps;
use super::device_head::DeviceHeadProps;
use super::device_list::DeviceListProps;
use super::header_bar::HeaderBarProps;
use super::label_dialog::LabelDialogProps;
use super::new_dialog::NewDialogProps;
use super::partitioner::Partitioner;
use super::pending_pane::PendingPaneProps;
use super::progress_dialog::ProgressDialogProps;
use super::resize_dialog::ResizeDialogProps;
use super::status_bar::StatusBarProps;
use super::toolbar::ToolbarProps;
use super::workspace::WorkspaceProps;

/// A partition editor in the manner of GParted and an installer's partitioning step: pick a
/// disk, drag a partition's edges on its bar, queue new partitions, deletes, formats, labels
/// and checks, see the bar preview the result, and apply the queue with a progress dialog.
#[component]
pub fn DiskPartitioner() -> impl IntoView {
    install_stylesheet("block-disk-partitioner", include_str!("block.css"));
    let parts = Partitioner::new();

    view! {
        column(class = "dpart", node_ref = parts.root) {
            HeaderBar(parts = parts)
            Toolbar(parts = parts)
            row(class = "dpart__body") {
                DeviceList(parts = parts)
                column(class = "dpart__main") {
                    DeviceHead(parts = parts)
                    Workspace(parts = parts)
                    PendingPane(parts = parts)
                }
            }
            StatusBar(parts = parts)
            NewDialog(parts = parts)
            ResizeDialog(parts = parts)
            LabelDialog(parts = parts)
            ConfirmDialog(parts = parts)
            ProgressDialog(parts = parts)
        }
    }
}
