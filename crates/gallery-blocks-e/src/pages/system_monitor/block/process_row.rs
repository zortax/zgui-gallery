use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::data::PROCESSES;
use super::format;
use super::lifecycle::descendants;
use super::monitor::Monitor;

/// Every row's height, in CSS pixels, as `block.css` sets it. Rows are placed at multiples
/// of it, which is what lets them slide.
pub const ROW_HEIGHT: f32 = 30.0;

/// One process. Its place in the table is a `translateY` that transitions, so a reorder
/// slides it; when it is filtered out or ends it fades where it is.
///
/// The row is not a tab stop of its own: the table is, and the arrow keys move the selection
/// through it. `node` lets the table name the selected row to a screen reader.
#[component]
pub fn ProcessRow(monitor: Monitor, index: usize, node: NodeRef) -> impl IntoView {
    let process = PROCESSES[index];
    let pid = process.pid;
    let slot = move || {
        monitor.rows.with(|rows| {
            rows.iter()
                .position(|s| s.index == index)
                .map(|at| (at, rows[at].depth))
        })
    };
    // A hidden row keeps its last place, so it fades out where it was rather than flying off.
    let last = StoredValue::new((0usize, 0u8));
    let place = move || {
        if let Some(found) = slot() {
            last.set_value(found);
        }
        last.get_value()
    };
    let transform = move || Some(format!("translateY({}px)", place().0 as f32 * ROW_HEIGHT));
    let depth = move || Some(place().1.to_string());
    let hidden = move || slot().is_none().then(|| "true".to_owned());
    let selected = move || monitor.selected.get() == Some(pid);
    let parent = move || monitor.tree.get() && monitor.ended.with(|e| descendants(index, e) > 0);
    let collapsed = move || monitor.collapsed.with(|c| c.contains(&pid));
    let sample = move || monitor.live.with(|live| live.processes[index]);
    let memory = move || format::memory(sample().memory);
    // A quarter of all CPUs fills the bar: one process rarely takes more.
    let meter = move || Some(format!("scaleX({:.3})", (sample().cpu / 25.0).min(1.0)));

    view! {
        box(
            class = "sysmon-row-slot",
            style:transform = transform,
            attr:data-hidden = hidden,
            a11y:hidden = move || slot().is_none()
        ) {
            control(
                class = "sysmon-row",
                node_ref = node,
                tabindex = Focus::Programmatic,
                attr:data-selected = move || selected().then(|| "true".to_owned()),
                attr:data-stopped = move || monitor.is_stopped(pid).then(|| "true".to_owned()),
                a11y:role = {Role::Row},
                a11y:label = format!("{} ({pid})", process.name),
                a11y:selected = move || selected(),
                on:click = move |_| monitor.select(pid),
                on:pointer_down = move |ev| {
                    if ev.button == Some(PointerButton::Secondary) {
                        monitor.select(pid);
                    }
                }
            ) {
                row(class = "sysmon-row__name", var:--depth = depth) {
                    control(
                        class = "sysmon-row__twisty",
                        attr:data-parent = move || parent().then(|| "true".to_owned()),
                        attr:data-collapsed = move || collapsed().then(|| "true".to_owned()),
                        tabindex = Focus::Programmatic,
                        a11y:label = "Show or hide child processes",
                        on:click:stop = move |_| monitor.toggle_collapsed(pid)
                    ) {
                        Lucide(icon = lucide::CHEVRON_DOWN, size = IconSize::Sm)
                    }
                    // A stopped process shows a pause sign in its icon's place.
                    box(class = "sysmon-proc-icon") {
                        Lucide(icon = process.icon, size = IconSize::Sm, class = "sysmon-proc-icon__own")
                        Lucide(icon = lucide::PAUSE, size = IconSize::Sm, class = "sysmon-proc-icon__paused")
                    }
                    text(class = "sysmon-row__label") {{process.name}}
                }
                text(class = "sysmon-cell sysmon-cell--user") {{process.user}}
                box(class = "sysmon-cell sysmon-cell--cpu") {
                    box(class = "sysmon-cell__meter") {
                        box(class = "sysmon-cell__fill", style:transform = meter)
                    }
                    text(class = "sysmon-num") {{move || format::percent(sample().cpu)}}
                }
                row(class = "sysmon-cell sysmon-cell--memory") {
                    text(class = "sysmon-num") {{move || memory().0}}
                    text(class = "sysmon-unit") {{move || memory().1}}
                }
                text(class = "sysmon-cell sysmon-cell--pid sysmon-num") {{pid.to_string()}}
            }
        }
    }
}
