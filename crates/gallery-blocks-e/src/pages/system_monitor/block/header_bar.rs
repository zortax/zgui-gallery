use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::{HOST, SYSTEM};
use super::monitor::Monitor;

/// The title, the view switcher and the load average.
#[component]
pub fn HeaderBar(monitor: Monitor) -> impl IntoView {
    let load = move || {
        monitor.live.with(|live| {
            let [one, five, fifteen] = live.load;
            format!("{one:.2}  {five:.2}  {fifteen:.2}")
        })
    };

    view! {
        box(class = "sysmon-header") {
            row(class = "sysmon-header__brand") {
                box(class = "sysmon-header__logo") { Lucide(icon = lucide::ACTIVITY) }
                column(class = "sysmon-header__titles") {
                    text(class = "sysmon-header__title") {"System Monitor"}
                    text(class = "sysmon-header__host") {{format!("{HOST} · {SYSTEM}")}}
                }
            }
            TabsList(class = "sysmon-header__tabs") {
                TabsTrigger(value = "processes", class = "sysmon-tab--processes") {
                    Lucide(icon = lucide::LIST)
                    "Processes"
                }
                TabsTrigger(value = "resources", class = "sysmon-tab--resources") {
                    Lucide(icon = lucide::CHART_LINE)
                    "Resources"
                }
                TabsTrigger(value = "filesystems", class = "sysmon-tab--filesystems") {
                    Lucide(icon = lucide::HARD_DRIVE)
                    "File Systems"
                }
            }
            row(class = "sysmon-header__status", a11y:role = {Role::Status}) {
                text(class = "sysmon-header__label") {"Load"}
                text(class = "sysmon-header__load") {{move || load()}}
            }
        }
    }
}
