use zgui::prelude::*;
use zgui::{component, view};

use super::data::PROCESSES;
use super::monitor::Monitor;

/// Whether the selected process is running, sleeping or stopped.
///
/// The three labels share one grid cell and only the current one is visible, so the chip is
/// always as wide as "Sleeping" and the name beside it never moves.
#[component]
pub fn StateChip(monitor: Monitor) -> impl IntoView {
    let state = move || {
        let index = monitor.selected_index()?;
        let pid = PROCESSES[index].pid;
        let cpu = monitor.live.with(|live| live.processes[index].cpu);
        Some(
            if monitor.is_stopped(pid) {
                "stopped"
            } else if cpu >= 0.5 {
                "running"
            } else {
                "sleeping"
            }
            .to_owned(),
        )
    };

    view! {
        box(class = "sysmon-chip", attr:data-state = state) {
            box(class = "sysmon-chip__dot")
            box(class = "sysmon-chip__labels") {
                text(class = "sysmon-chip__label", attr:data-for = "running") {"Running"}
                text(class = "sysmon-chip__label", attr:data-for = "sleeping") {"Sleeping"}
                text(class = "sysmon-chip__label", attr:data-for = "stopped") {"Stopped"}
            }
        }
    }
}
