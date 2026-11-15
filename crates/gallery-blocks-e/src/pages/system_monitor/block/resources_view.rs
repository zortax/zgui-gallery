use zgui::prelude::*;
use zgui::{component, view};

use super::cpu_card::CpuCardProps;
use super::memory_card::MemoryCardProps;
use super::monitor::Monitor;
use super::network_card::NetworkCardProps;

/// Every CPU, memory and swap, and the network, over the last minute.
#[component]
pub fn ResourcesView(monitor: Monitor) -> impl IntoView {
    view! {
        column(class = "sysmon-resources") {
            CpuCard(monitor = monitor)
            row(class = "sysmon-resources__pair") {
                MemoryCard(monitor = monitor)
                NetworkCard(monitor = monitor)
            }
        }
    }
}
