use gallery_kit::icons::LucideProps;
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::MOUNTS;
use super::format;
use super::monitor::Monitor;

/// One file system: where it is mounted, how large and how full it is, and its traffic.
#[component]
pub fn MountRow(monitor: Monitor, index: usize) -> impl IntoView {
    let mount = MOUNTS[index];
    let sample = move || monitor.live.with(|l| l.mounts[index]);
    let used = Signal::derive_local(move || Some(sample().used / mount.total * 100.0));
    // The bar turns amber past 85 % and red past 95 %, as a disk that is filling up should.
    let level = move || {
        let share = used.get().unwrap_or_default();
        Some(
            if share >= 95.0 {
                "critical"
            } else if share >= 85.0 {
                "high"
            } else {
                "normal"
            }
            .to_owned(),
        )
    };

    view! {
        row(class = "sysmon-mount", a11y:role = {Role::Row}) {
            row(class = "sysmon-mount__where") {
                box(class = "sysmon-card__icon sysmon-mount__icon") { Lucide(icon = mount.icon) }
                column(class = "sysmon-mount__names") {
                    text(class = "sysmon-mount__dir") {{mount.directory}}
                    text(class = "sysmon-mount__device") {{mount.device}}
                }
            }
            text(class = "sysmon-mount__kind") {{mount.kind}}
            text(class = "sysmon-mount__num sysmon-num") {{format::size(mount.total)}}
            text(class = "sysmon-mount__num sysmon-num") {{move || format::size(mount.total - sample().used)}}
            row(class = "sysmon-mount__usage") {
                Progress(
                    value = used,
                    label = format!("{} used", mount.directory),
                    class = "sysmon-mount__bar",
                    attr:data-level = level
                )
                text(class = "sysmon-mount__pct sysmon-num") {{
                    move || format!("{:.0}%", used.get().unwrap_or_default())
                }}
            }
            text(class = "sysmon-mount__num sysmon-num") {{move || format::mbps(sample().read)}}
            text(class = "sysmon-mount__num sysmon-num") {{move || format::mbps(sample().write)}}
        }
    }
}
