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

/// What the network received and sent over the last minute, on one shared scale.
#[component]
pub fn NetworkCard(monitor: Monitor) -> impl IntoView {
    let read = move |f: fn(&Live) -> String| Signal::derive_local(move || monitor.live.with(f));
    // Both series share a ceiling that steps in powers of two, so the scale changes rarely
    // and the two traces stay comparable.
    let ceiling = Signal::derive_local(move || {
        monitor.live.with(|l| {
            let peak = l
                .received
                .iter()
                .chain(&l.sent)
                .copied()
                .fold(0.0, f64::max);
            format::rate_scale(peak)
        })
    });

    view! {
        column(class = "sysmon-card sysmon-card--network") {
            CardHead(
                icon = lucide::ETHERNET_PORT,
                title = "Network",
                caption = "wlan0 · Wi-Fi 6, 1.2 Gbit/s",
                figure = read(|l| format::rate(Live::now(&l.received))),
                figure_label = "receiving"
            )
            HistoryGraph(
                class = "sysmon-card__graph",
                ceiling = Signal::derive_local(move || format::scale_label(ceiling.get()))
            ) {
                Trace(
                    values = monitor.history(|l| &l.received),
                    max = ceiling,
                    tone = "received",
                    phase = monitor.phase()
                )
                Trace(values = monitor.history(|l| &l.sent), max = ceiling, tone = "sent", phase = monitor.phase())
            }
            row(class = "sysmon-card__legend") {
                Readout(
                    tone = "received",
                    label = "Receiving",
                    value = read(|l| format::rate(Live::now(&l.received))),
                    detail = read(|l| format!("{} received in all", format::gib(l.received_total)))
                )
                Readout(
                    tone = "sent",
                    label = "Sending",
                    value = read(|l| format::rate(Live::now(&l.sent))),
                    detail = read(|l| format!("{} sent in all", format::gib(l.sent_total)))
                )
            }
        }
    }
}
