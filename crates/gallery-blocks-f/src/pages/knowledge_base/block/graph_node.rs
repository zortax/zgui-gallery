use zgui::prelude::*;
use zgui::{component, view};
use zgui_flow::prelude::*;

use super::kb::Kb;

/// The note the graph is lit around: the one under the pointer, or else the open one.
pub fn focus(kb: Kb) -> Option<u32> {
    kb.hovered.get().or_else(|| kb.active.get())
}

/// Whether `a` and `b` are linked, either way.
pub fn linked(kb: Kb, a: u32, b: u32) -> bool {
    kb.index.with(|index| {
        index.links.get(&a).is_some_and(|to| to.contains(&b))
            || index.links.get(&b).is_some_and(|to| to.contains(&a))
    })
}

/// One note in the graph: a dot sized by how linked the note is, and its title under it.
///
/// Edges meet at the dot's centre: the node's two handles sit there with no size, so a straight
/// edge runs from centre to centre and the dot covers its ends.
#[component]
pub fn GraphNode(kb: Kb, props: NodeProps<u32, ()>) -> impl IntoView {
    let id = props.flow.node_data(&props.id).unwrap_or_default();
    let size = move || {
        let degree = kb.index.with(|index| index.degree(id)) as f32;
        Some(format!("{}px", 10.0 + degree.min(9.0) * 1.6))
    };
    let flag = |on: bool| on.then(|| "true".to_owned());
    let current = move || kb.active.get() == Some(id);
    let near = move || focus(kb).is_some_and(|f| f != id && linked(kb, f, id));
    let faded = move || {
        kb.hovered
            .get()
            .is_some_and(|f| f != id && !linked(kb, f, id))
    };

    view! {
        column(
            class = "kb-gnode",
            attr:data-current = move || flag(current()),
            attr:data-near = move || flag(near()),
            attr:data-faded = move || flag(faded()),
            a11y:role = {Role::Button},
            a11y:label = move || kb.title(id),
            on:pointer_enter = move |_| kb.hovered.set(Some(id)),
            on:pointer_leave = move |_| {
                if kb.hovered.get_untracked() == Some(id) {
                    kb.hovered.set(None);
                }
            }
        ) {
            box(class = "kb-gnode__slot") {
                box(class = "kb-gnode__dot", style:width = size, style:height = size) {
                    Handle(kind = HandleKind::Source, connectable = false, class = "kb-gnode__anchor")
                    Handle(kind = HandleKind::Target, connectable = false, class = "kb-gnode__anchor")
                }
            }
            text(class = "kb-gnode__label") {{move || kb.title(id)}}
        }
    }
}
