use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::data::{MEMORY_TOTAL, PROCESSES, SWAP_TOTAL};
use super::format;
use super::live::Live;
use super::monitor::Monitor;

/// The line along the bottom: the machine at a glance, whichever view is showing.
#[component]
pub fn StatusBar(monitor: Monitor) -> impl IntoView {
    let read = move |f: fn(&Live) -> String| move || monitor.live.with(f);
    let processes = move || {
        let n = PROCESSES.len() - monitor.ended.with(Vec::len);
        let threads: u32 = monitor
            .live
            .with(|l| l.processes.iter().map(|s| s.threads).sum());
        format!("{n} processes · {threads} threads")
    };

    view! {
        row(class = "sysmon-status", a11y:role = {Role::Status}) {
            row(class = "sysmon-status__item") {
                // The dot pulses with a CSS animation; nothing in Rust drives it.
                box(class = "sysmon-status__pulse")
                text {"Live"}
            }
            text(class = "sysmon-status__item sysmon-status__processes") {{move || processes()}}
            spacer()
            row(class = "sysmon-status__item") {
                text(class = "sysmon-status__key") {"CPU"}
                text(class = "sysmon-status__value sysmon-status__value--pct") {{
                    read(|l| format!("{}%", format::percent(l.cpu_total())))
                }}
            }
            row(class = "sysmon-status__item") {
                text(class = "sysmon-status__key") {"Memory"}
                text(class = "sysmon-status__value sysmon-status__value--pct") {{
                    read(|l| format!("{}%", format::percent(Live::now(&l.memory) / MEMORY_TOTAL * 100.0)))
                }}
            }
            row(class = "sysmon-status__item") {
                text(class = "sysmon-status__key") {"Swap"}
                text(class = "sysmon-status__value sysmon-status__value--pct") {{
                    read(|l| format!("{}%", format::percent(Live::now(&l.swap) / SWAP_TOTAL * 100.0)))
                }}
            }
            row(class = "sysmon-status__item") {
                Lucide(icon = lucide::ARROW_DOWN, size = IconSize::Sm, class = "sysmon-status__rx")
                text(class = "sysmon-status__value sysmon-status__value--rate") {{
                    read(|l| format::rate(Live::now(&l.received)))
                }}
                Lucide(icon = lucide::ARROW_UP, size = IconSize::Sm, class = "sysmon-status__tx")
                text(class = "sysmon-status__value sysmon-status__value--rate") {{
                    read(|l| format::rate(Live::now(&l.sent)))
                }}
            }
            row(class = "sysmon-status__item") {
                text(class = "sysmon-status__key") {"Up"}
                text(class = "sysmon-status__value sysmon-status__value--uptime") {{
                    read(|l| format::uptime(l.uptime))
                }}
            }
        }
    }
}
