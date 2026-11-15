use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::capture::capture;
use super::data::{FUNCS, THREADS};
use super::flame_node::{FlameNodeProps, ROW};
use super::format::{duration, grouped, percent};
use super::icicle::{Node, icicle};
use super::session::Session;

/// The aggregated flame graph of one thread over the frames in scope: every call path merged,
/// widest first, outermost on top. Clicking a node outlines that function in the timeline.
///
/// What the pointer is over is told on a line of its own under the graph, which is always
/// there, so the graph never moves to make room for it.
#[component]
pub fn FlameGraph(session: Session) -> impl IntoView {
    let thread = Memo::new(move |_| {
        session
            .flame_thread
            .with(|picked| picked.first().and_then(|t| t.parse::<usize>().ok()))
            .unwrap_or(0)
    });
    let graph = Memo::new(move |_| icicle(capture(), thread.get(), session.scope.get()));
    let hovered = RwSignal::new_local(None::<String>);
    let hint = move || {
        let (nodes, total) = graph.get();
        let Some(node) = hovered
            .get()
            .and_then(|key| nodes.into_iter().find(|n| n.key == key))
        else {
            return format!("{} on {}", duration(total), THREADS[thread.get()].name);
        };
        format!(
            "{}  ·  {}  ·  {}  ·  {} of {}",
            FUNCS[usize::from(node.func)].name,
            if node.calls == 1 {
                "1 call".to_owned()
            } else {
                format!("{} calls", grouped(node.calls))
            },
            duration(node.total),
            percent(node.total, total),
            THREADS[thread.get()].name
        )
    };
    let items = THREADS
        .iter()
        .enumerate()
        .map(|(index, info)| {
            view! { ToggleGroupItem(value = index.to_string(), class = "prof-flame__thread") {{info.name}} }.into_view()
        })
        .collect::<Vec<_>>();
    // One thread is always shown: pressing the pressed thread again keeps it.
    let picked = Binding::controlled(session.flame_thread, move |next: Vec<String>| {
        if !next.is_empty() {
            session.flame_thread.set(next);
        }
    });
    let depth = THREADS.iter().map(|t| t.depth).max().unwrap_or(1) as f64;

    view! {
        column(class = "prof-flame") {
            row(class = "prof-flame__bar") {
                ToggleGroup(
                    value = picked,
                    variant = ToggleVariant::Outline,
                    size = ToggleSize::Sm,
                    label = "Thread",
                    class = "prof-flame__threads"
                ) {
                    {items}
                }
                text(class = "prof-flame__hint") {{move || hint()}}
            }
            box(class = "prof-flame__body") {
                box(class = "prof-flame__nodes", style:height = format!("{}px", ROW * depth)) {
                    for node in move || graph.get().0, key = |node: &Node| node.key.clone() {
                        FlameNode(session = session, graph = graph, key = node.key.clone(), hovered = hovered)
                    }
                }
            }
        }
    }
}
