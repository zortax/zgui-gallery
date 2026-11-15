use gallery_kit::icons::lucide;
use zgui::prelude::*;
use zgui::{component, view};

use super::card_head::CardHeadProps;
use super::data::{MEMORY_TOTAL, SWAP_TOTAL};
use super::format;
use super::history_graph::HistoryGraphProps;
use super::live::Live;
use super::monitor::Monitor;
use super::readout::ReadoutProps;
use super::trace::TraceProps;

/// Memory and swap in use over the last minute, as shares of what there is.
#[component]
pub fn MemoryCard(monitor: Monitor) -> impl IntoView {
    let read = move |f: fn(&Live) -> String| Signal::derive_local(move || monitor.live.with(f));

    view! {
        column(class = "sysmon-card sysmon-card--memory") {
            CardHead(
                icon = lucide::MEMORY_STICK,
                title = "Memory and swap",
                caption = "15.4 GiB memory · 8.00 GiB swap",
                figure = read(|l| format!("{}%", format::percent(Live::now(&l.memory) / MEMORY_TOTAL * 100.0))),
                figure_label = "memory used"
            )
            HistoryGraph(class = "sysmon-card__graph", ceiling = Signal::stored_local("100%".to_owned())) {
                Trace(
                    values = Signal::derive_local(move || {
                        monitor.live.with(|l| l.memory.iter().map(|v| v / MEMORY_TOTAL * 100.0).collect())
                    }),
                    max = Signal::stored_local(100.0),
                    tone = "memory",
                    phase = monitor.phase()
                )
                Trace(
                    values = Signal::derive_local(move || {
                        monitor.live.with(|l| l.swap.iter().map(|v| v / SWAP_TOTAL * 100.0).collect())
                    }),
                    max = Signal::stored_local(100.0),
                    tone = "swap",
                    phase = monitor.phase()
                )
            }
            row(class = "sysmon-card__legend") {
                Readout(
                    tone = "memory",
                    label = "Memory",
                    value = read(|l| format::gib(Live::now(&l.memory))),
                    detail = read(|l| format!("of {MEMORY_TOTAL:.1} GiB · {} cache", format::gib(l.cache)))
                )
                Readout(
                    tone = "swap",
                    label = "Swap",
                    value = read(|l| format::gib(Live::now(&l.swap))),
                    detail = read(|l| format!("of {SWAP_TOTAL:.2} GiB · {}%", format::percent(Live::now(&l.swap) / SWAP_TOTAL * 100.0)))
                )
            }
        }
    }
}
