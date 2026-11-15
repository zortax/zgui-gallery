use gallery_kit::icons::lucide;
use zgui::prelude::*;
use zgui::{component, view};

use super::card_head::CardHeadProps;
use super::format;
use super::history_graph::HistoryGraphProps;
use super::live::Live;
use super::monitor::Monitor;
use super::readout::ReadoutProps;
use super::trace::TraceProps;

/// Reads and writes across every disk over the last minute.
#[component]
pub fn DiskActivity(monitor: Monitor) -> impl IntoView {
    let read = move |f: fn(&Live) -> String| Signal::derive_local(move || monitor.live.with(f));
    let ceiling = Signal::derive_local(move || {
        monitor.live.with(|l| {
            let peak = l
                .disk_read
                .iter()
                .chain(&l.disk_write)
                .copied()
                .fold(0.0, f64::max);
            [10.0, 25.0, 50.0, 100.0, 250.0]
                .into_iter()
                .find(|c| *c >= peak)
                .unwrap_or(500.0)
        })
    });

    view! {
        column(class = "sysmon-card sysmon-card--disks") {
            CardHead(
                icon = lucide::ACTIVITY,
                title = "Disk activity",
                caption = "nvme0n1, sda and sdb together",
                figure = read(|l| format::mbps(Live::now(&l.disk_write))),
                figure_label = "writing"
            )
            row(class = "sysmon-card__split") {
                HistoryGraph(
                    class = "sysmon-card__graph",
                    ceiling = Signal::derive_local(move || format!("{:.0} MB/s", ceiling.get()))
                ) {
                    Trace(values = monitor.history(|l| &l.disk_read), max = ceiling, tone = "received", phase = monitor.phase())
                    Trace(values = monitor.history(|l| &l.disk_write), max = ceiling, tone = "sent", phase = monitor.phase())
                }
                column(class = "sysmon-card__side-legend") {
                    Readout(
                        tone = "received",
                        label = "Reading",
                        value = read(|l| format::mbps(Live::now(&l.disk_read))),
                        detail = read(|l| format!("Peak {}", format::mbps(l.disk_read.iter().copied().fold(0.0, f64::max))))
                    )
                    Readout(
                        tone = "sent",
                        label = "Writing",
                        value = read(|l| format::mbps(Live::now(&l.disk_write))),
                        detail = read(|l| format!("Peak {}", format::mbps(l.disk_write.iter().copied().fold(0.0, f64::max))))
                    )
                }
            }
        }
    }
}
