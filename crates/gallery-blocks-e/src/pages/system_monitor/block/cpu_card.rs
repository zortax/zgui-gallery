use gallery_kit::icons::lucide;
use zgui::prelude::*;
use zgui::{component, view};

use super::card_head::CardHeadProps;
use super::core_graph::CoreGraphProps;
use super::data::{CORES, CPU_MODEL};
use super::format;
use super::monitor::Monitor;

/// One small graph per CPU, all on the same 0–100 % scale so they compare at a glance.
#[component]
pub fn CpuCard(monitor: Monitor) -> impl IntoView {
    let total = Signal::derive_local(move || {
        monitor
            .live
            .with(|live| format!("{}%", format::percent(live.cpu_total())))
    });
    let cores = (0..CORES)
        .map(|core| view! { CoreGraph(monitor = monitor, core = core) }.into_view())
        .collect::<Vec<_>>();

    view! {
        column(class = "sysmon-card sysmon-card--cpu") {
            CardHead(icon = lucide::CPU, title = "CPU", caption = CPU_MODEL, figure = total, figure_label = "in use")
            box(class = "sysmon-cores") {{cores}}
        }
    }
}
