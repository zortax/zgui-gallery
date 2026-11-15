use zgui::prelude::*;
use zgui::{component, view};
use zgui_flow::prelude::*;

use super::graph_node::focus;
use super::kb::Kb;

/// The note at one end of an edge, from its node's id (`n12`).
fn end(id: &str) -> u32 {
    id.trim_start_matches('n').parse().unwrap_or_default()
}

/// A link in the graph: a straight line, lit when it touches the note the graph is lit around
/// and faded while the pointer is on a note it does not touch.
#[component]
pub fn LinkEdge(kb: Kb, props: EdgeProps<u32, ()>) -> impl IntoView {
    let (a, b) = props
        .flow
        .with_edge(&props.id, |e| {
            (end(e.source.as_str()), end(e.target.as_str()))
        })
        .unwrap_or_default();
    let route = props.route;
    let path = move || route.with(|r| r.as_ref().map(|r| r.path.clone()));
    let touches = move |id: u32| id == a || id == b;
    let flag = |on: bool| on.then(|| "true".to_owned());
    view! {
        box(
            class = "kb-gedge",
            attr:data-lit = move || flag(focus(kb).is_some_and(touches)),
            attr:data-faded = move || flag(kb.hovered.get().is_some_and(|h| !touches(h)))
        ) {
            EdgeLine(path = path, animated = || false)
        }
    }
}
