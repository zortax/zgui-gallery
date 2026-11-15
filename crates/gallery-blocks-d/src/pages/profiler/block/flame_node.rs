use zgui::prelude::*;
use zgui::{component, view};

use super::capture::Micros;
use super::data::FUNCS;
use super::format::duration;
use super::icicle::Node;
use super::session::Session;

/// The height of one level of the flame graph, in CSS pixels.
pub const ROW: f64 = 24.0;
/// Nodes narrower than this share of the graph are too narrow for text and show only colour.
const NARROW: f64 = 0.025;

/// One merged call path. The node keeps its element while the scope changes and reads its place
/// from the graph, so a new range of frames slides the nodes to their new widths.
#[component]
pub fn FlameNode(
    session: Session,
    graph: Memo<(Vec<Node>, Micros)>,
    key: String,
    hovered: RwSignal<Option<String>, LocalStorage>,
) -> impl IntoView {
    let node = {
        let key = key.clone();
        Memo::new(move |_| graph.with(|(nodes, _)| nodes.iter().find(|n| n.key == key).cloned()))
    };
    let func = node.get_untracked().map_or(0, |n| n.func);
    let info = &FUNCS[usize::from(func)];
    let pct = |share: f64| Some(format!("{:.4}%", share * 100.0));
    let on = |yes: bool| yes.then(|| "true".to_owned());
    let enter = key.clone();

    view! {
        row(
            class = "prof-fnode",
            attr:data-stage = info.stage.key(),
            attr:data-focus = move || on(session.focus.get() == Some(func)),
            attr:data-dim = move || on(session.dimmed(func)),
            attr:data-narrow = move || node.get().and_then(|n| on(n.width < NARROW)),
            style:left = move || node.get().and_then(|n| pct(n.left)),
            style:width = move || node.get().and_then(|n| pct(n.width)),
            style:top = move || node.get().map(|n| format!("{}px", n.depth as f64 * ROW)),
            on:pointer_enter = move |_| hovered.set(Some(enter.clone())),
            on:pointer_leave = move |_| hovered.set(None),
            on:click = move |_| session.toggle_focus(func)
        ) {
            text(class = "prof-fnode__name") {{info.name}}
            text(class = "prof-fnode__time") {{move || node.get().map(|n| duration(n.total)).unwrap_or_default()}}
        }
    }
}
