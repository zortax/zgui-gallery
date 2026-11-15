use gallery_kit::icons::lucide;
use zgui::prelude::*;
use zgui::{component, view};

use super::card_head::CardHeadProps;
use super::data::MOUNTS;
use super::disk_activity::DiskActivityProps;
use super::format;
use super::monitor::Monitor;
use super::mount_row::MountRowProps;

/// Every mounted file system with how full it is, and what the disks are doing.
#[component]
pub fn FileSystemsView(monitor: Monitor) -> impl IntoView {
    let rows = (0..MOUNTS.len())
        .map(|index| view! { MountRow(monitor = monitor, index = index) }.into_view())
        .collect::<Vec<_>>();
    let free = Signal::derive_local(move || {
        monitor.live.with(|l| {
            let free: f64 = MOUNTS
                .iter()
                .zip(&l.mounts)
                .map(|(m, s)| m.total - s.used)
                .sum();
            format::size(free)
        })
    });

    view! {
        column(class = "sysmon-filesystems") {
            column(class = "sysmon-card sysmon-card--mounts") {
                CardHead(
                    icon = lucide::HARD_DRIVE,
                    title = "File systems",
                    caption = "6 mounted · 3 disks",
                    figure = free,
                    figure_label = "free in all"
                )
                column(class = "sysmon-mounts", a11y:role = {Role::Table}, a11y:label = "File systems") {
                    row(class = "sysmon-mounts__head", a11y:role = {Role::Row}) {
                        text(class = "sysmon-mount__where") {"Mounted at"}
                        text(class = "sysmon-mount__kind") {"Type"}
                        text(class = "sysmon-mount__num") {"Size"}
                        text(class = "sysmon-mount__num") {"Free"}
                        text(class = "sysmon-mount__usage") {"Used"}
                        text(class = "sysmon-mount__num") {"Read"}
                        text(class = "sysmon-mount__num") {"Write"}
                    }
                    {rows}
                }
            }
            DiskActivity(monitor = monitor)
        }
    }
}
