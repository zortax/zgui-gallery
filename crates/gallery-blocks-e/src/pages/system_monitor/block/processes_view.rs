use zgui::prelude::*;
use zgui::{component, view};

use super::end_process_dialog::EndProcessDialogProps;
use super::monitor::Monitor;
use super::process_details::ProcessDetailsProps;
use super::process_table::ProcessTableProps;
use super::process_toolbar::ProcessToolbarProps;

/// The process table beside the details of the selected process.
#[component]
pub fn ProcessesView(monitor: Monitor) -> impl IntoView {
    view! {
        row(class = "sysmon-procs") {
            column(class = "sysmon-procs__main") {
                ProcessToolbar(monitor = monitor)
                ProcessTable(monitor = monitor)
            }
            ProcessDetails(monitor = monitor)
            EndProcessDialog(monitor = monitor)
        }
    }
}
