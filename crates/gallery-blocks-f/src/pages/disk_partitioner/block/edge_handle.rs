use zgui::prelude::*;
use zgui::{component, view};

use super::drag::Edge;
use super::partitioner::Partitioner;

/// The grip on one edge of a partition. A press captures the pointer here, so every move and
/// the release come to this element wherever the pointer goes; the release lets the capture go
/// again in the same element.
#[component]
pub fn EdgeHandle(parts: Partitioner, id: u32, edge: Edge) -> impl IntoView {
    let mine = move || {
        parts
            .drag
            .with(|d| d.as_ref().is_some_and(|d| d.part == id && d.edge == edge))
    };
    let side = match edge {
        Edge::Start => "start",
        Edge::End => "end",
    };

    view! {
        box(
            class = "dpart-edge",
            attr:data-edge = side,
            attr:data-held = move || mine().then(|| "true".to_owned()),
            a11y:hidden = true,
            on:pointer_down = move |ev| {
                if ev.button == Some(PointerButton::Primary) {
                    ev.prevent_default();
                    ev.stop_propagation();
                    parts.select(super::model::SegKey::Part(id));
                    parts.press_edge(id, edge, ev.position.x.0);
                    ev.capture_pointer();
                    parts.table_port.focus();
                }
            },
            on:pointer_move = move |ev| {
                if mine() {
                    parts.drag_to(ev.position.x.0);
                }
            },
            on:pointer_up = move |ev| {
                if ev.button == Some(PointerButton::Primary) && mine() {
                    ev.release_pointer();
                    parts.release_edge();
                }
            },
            on:pointer_cancel = move |ev| {
                ev.release_pointer();
                parts.cancel_drag();
            }
        ) {
            box(class = "dpart-edge__grip")
        }
    }
}
