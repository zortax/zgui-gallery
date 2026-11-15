use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::data::{HISTORY, PROCESSES};
use super::detail_fact::DetailFactProps;
use super::format;
use super::history_graph::HistoryGraphProps;
use super::monitor::Monitor;
use super::process_actions::ProcessActionsProps;
use super::readings::index_of;
use super::state_chip::StateChipProps;
use super::trace::TraceProps;

/// The selected process in full: its CPU over the last minute, its facts and what can be
/// done to it.
///
/// Every part is there whether or not anything is selected. With no selection the values
/// read "—", so the panel never changes size or shape.
#[component]
pub fn ProcessDetails(monitor: Monitor) -> impl IntoView {
    let index = move || monitor.selected_index();
    let value = move |f: fn(usize, &Monitor) -> String| {
        move || index().map_or_else(|| "—".to_owned(), |i| f(i, &monitor))
    };
    let icon = Signal::derive_local(move || index().map_or(lucide::CPU, |i| PROCESSES[i].icon));
    let name = move || index().map_or("Nothing selected", |i| PROCESSES[i].name);
    let caption = move || match index() {
        Some(i) => format!("ID {} · {}", PROCESSES[i].pid, PROCESSES[i].user),
        None => "Choose a process".to_owned(),
    };
    let cpu = Signal::derive_local(move || match index() {
        Some(i) => monitor
            .live
            .with(|live| live.process_cpu[i].iter().copied().collect()),
        None => vec![0.0; HISTORY],
    });
    // The ceiling steps between round values, so the label changes rarely and never jumps
    // in width.
    let ceiling = Signal::derive_local(move || {
        let peak = cpu.with(|v| v.iter().copied().fold(0.0, f64::max));
        [5.0, 10.0, 25.0, 50.0, 100.0]
            .into_iter()
            .find(|c| *c >= peak)
            .unwrap_or(100.0)
    });

    view! {
        column(
            class = "sysmon-details",
            attr:data-empty = move || index().is_none().then(|| "true".to_owned()),
            a11y:role = {Role::Region},
            a11y:label = "Process details"
        ) {
            row(class = "sysmon-details__head") {
                box(class = "sysmon-details__icon") { Lucide(icon = icon) }
                column(class = "sysmon-details__titles") {
                    text(class = "sysmon-details__name") {{move || name()}}
                    row(class = "sysmon-details__sub") {
                        text(class = "sysmon-details__caption") {{move || caption()}}
                        StateChip(monitor = monitor)
                    }
                }
            }
            column(class = "sysmon-details__section") {
                row(class = "sysmon-details__metric") {
                    text(class = "sysmon-details__key") {"CPU, last minute"}
                    text(class = "sysmon-details__now sysmon-num") {{
                        value(|i, m| format!("{}%", format::percent(m.live.with(|l| l.processes[i].cpu))))
                    }}
                }
                HistoryGraph(
                    class = "sysmon-details__graph",
                    ceiling = Signal::derive_local(move || format!("{:.0}%", ceiling.get()))
                ) {
                    Trace(values = cpu, max = ceiling, tone = "cpu", phase = monitor.phase())
                }
            }
            column(class = "sysmon-details__facts") {
                DetailFact(label = "Resident", value = Signal::derive_local(value(|i, m| {
                    format::memory_text(m.live.with(|l| l.processes[i].memory))
                })))
                DetailFact(label = "Shared", value = Signal::derive_local(value(|i, m| {
                    format::memory_text(m.live.with(|l| l.processes[i].memory) * 0.18)
                })))
                DetailFact(label = "Virtual", value = Signal::derive_local(value(|i, m| {
                    format::memory_text(m.live.with(|l| l.processes[i].memory) * 6.5 + 1_024.0)
                })))
                DetailFact(label = "CPU time", value = Signal::derive_local(value(|i, m| {
                    format::cpu_time(m.live.with(|l| l.processes[i].cpu_time))
                })))
                DetailFact(label = "Threads", value = Signal::derive_local(value(|i, m| {
                    m.live.with(|l| l.processes[i].threads).to_string()
                })))
                DetailFact(label = "Parent", value = Signal::derive_local(value(|i, _| {
                    PROCESSES[i].parent.and_then(index_of).map_or_else(
                        || "—".to_owned(),
                        |p| format!("{} ({})", PROCESSES[p].name, PROCESSES[p].pid),
                    )
                })))
                DetailFact(label = "Priority", value = Signal::derive_local(value(|i, _| {
                    let nice = PROCESSES[i].nice;
                    let word = match nice { n if n < 0 => "High", 0 => "Normal", _ => "Very low" };
                    format!("{word} (nice {nice})")
                })))
                DetailFact(label = "Started", value = Signal::derive_local(value(|i, _| PROCESSES[i].started.to_owned())))
            }
            column(class = "sysmon-details__command") {
                text(class = "sysmon-details__key") {"Command line"}
                box(class = "sysmon-details__cmdline") {
                    text {{value(|i, _| PROCESSES[i].command.to_owned())}}
                }
            }
            spacer()
            ProcessActions(monitor = monitor)
        }
    }
}
