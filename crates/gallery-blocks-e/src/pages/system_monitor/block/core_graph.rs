use zgui::prelude::*;
use zgui::{component, view};

use super::format;
use super::history_graph::HistoryGraphProps;
use super::live::Live;
use super::monitor::Monitor;
use super::trace::TraceProps;

/// One CPU's last minute.
#[component]
pub fn CoreGraph(monitor: Monitor, core: usize) -> impl IntoView {
    let now = move || {
        monitor
            .live
            .with(|live| format!("{}%", format::percent(Live::now(&live.cores[core]))))
    };

    view! {
        column(class = "sysmon-core") {
            row(class = "sysmon-core__head") {
                text(class = "sysmon-core__name") {{format!("CPU {}", core + 1)}}
                text(class = "sysmon-core__value sysmon-num") {{move || now()}}
            }
            HistoryGraph(class = "sysmon-core__graph", ceiling = Signal::stored_local("100%".to_owned())) {
                Trace(
                    values = monitor.history(move |live| &live.cores[core]),
                    max = Signal::stored_local(100.0),
                    tone = "cpu",
                    phase = monitor.phase()
                )
            }
        }
    }
}
