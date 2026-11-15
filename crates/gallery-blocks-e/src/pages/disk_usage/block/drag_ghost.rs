use gallery_kit::icons::{IconSize, LucideProps};
use zgui::prelude::*;
use zgui::{component, view};

use super::format;
use super::usage::{Drag, Usage};

/// How wide the ghost is at most, in CSS pixels; it keeps that far from the block's right edge.
const WIDTH: f32 = 260.0;

/// The entry under the pointer during a drag. It floats over the whole block, placed against
/// its corner, so neither the map's clip nor the list's scrolling cuts it off.
#[component]
pub fn DragGhost(usage: Usage) -> impl IntoView {
    let place = move |pick: fn(&Drag) -> f32| {
        usage
            .drag
            .with(|d| d.as_ref().map(|d| format!("{}px", pick(d))))
    };
    let id = move || usage.drag.with(|d| d.map(|d| d.id));
    let name = move || {
        id().map(|id| usage.tree_untracked().node(id).name.clone())
            .unwrap_or_default()
    };
    let size = move || {
        id().map(|id| usage.sizes.with(|s| format::bytes(s.bytes(id))))
            .unwrap_or_default()
    };
    let icon = move || {
        let tree = usage.tree_untracked();
        id().map(|id| {
            let node = tree.node(id);
            (node.kind, node.folder)
        })
    };

    view! {
        if move || usage.dragging() {
            row(
                class = "dusage-ghost",
                a11y:hidden = true,
                attr:data-over = move || usage.drag.with(|d| d.is_some_and(|d| d.over).then(|| "true".to_owned())),
                style:left = move || place(|d| (d.x + 12.0).min(d.room - WIDTH - 8.0)),
                style:top = move || place(|d| d.y + 10.0)
            ) {
                box(class = "dusage-ghost__icon", attr:data-kind = move || icon().map(|(k, _)| k.key().to_owned())) {
                    {move || icon().map(|(kind, folder)| view! { Lucide(icon = kind.icon(folder), size = IconSize::Sm) }.into_view())}
                }
                text(class = "dusage-ghost__name") {{move || name()}}
                text(class = "dusage-ghost__size") {{move || size()}}
            }
        } else {}
    }
}
