use core::time::Duration;

use zgui::prelude::*;
use zgui::view::time::IntervalHandle;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::file_systems_view::FileSystemsViewProps;
use super::header_bar::HeaderBarProps;
use super::monitor::Monitor;
use super::processes_view::ProcessesViewProps;
use super::resources_view::ResourcesViewProps;
use super::status_bar::StatusBarProps;

/// A system monitor: live processes, resource graphs and file systems.
#[component]
pub fn SystemMonitor() -> impl IntoView {
    install_stylesheet("block-system-monitor", include_str!("block.css"));
    let monitor = Monitor::new();

    // A new reading once a second. That is periodic behaviour, not animation: the timer only
    // changes data, and every movement it causes is a CSS transition or keyframe animation.
    // Dropping the handle stops the clock, so it is kept for the component's lifetime.
    let clock = StoredValue::new_local(None::<IntervalHandle>);
    clock.set_value(Some(set_interval(Duration::from_secs(1), move || {
        monitor.tick()
    })));

    // The views are tabs. All three stay mounted and share one grid cell, so switching
    // cross-fades between panels of the same size and nothing around them moves.
    view! {
        Tabs(value = monitor.view, class = "sysmon", label = "System Monitor") {
            HeaderBar(monitor = monitor)
            box(class = "sysmon__views") {
                TabsContent(value = "processes", keep_mounted = true, class = "sysmon-view") {
                    ProcessesView(monitor = monitor)
                }
                TabsContent(value = "resources", keep_mounted = true, class = "sysmon-view") {
                    ResourcesView(monitor = monitor)
                }
                TabsContent(value = "filesystems", keep_mounted = true, class = "sysmon-view") {
                    FileSystemsView(monitor = monitor)
                }
            }
            StatusBar(monitor = monitor)
        }
    }
}
