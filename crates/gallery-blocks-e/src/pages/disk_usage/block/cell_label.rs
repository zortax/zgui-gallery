use zgui::prelude::*;
use zgui::{component, view};

use super::format;
use super::squarify::HEADER;
use super::tree::Id;
use super::usage::Usage;

/// One cell's name and size. A folder's sit in its strip on one line, and the size wraps out of
/// sight when both do not fit; a file's fill the top of its cell on two lines. Nothing is drawn
/// past the cell. The label follows the cell as it eases, so it is placed from the frame being
/// drawn rather than from the layout.
#[component]
pub fn CellLabel(usage: Usage, id: Id) -> impl IntoView {
    let tree = usage.tree_untracked();
    let node = tree.node(id);
    let name = node.name.clone();
    let kind = node.kind;
    let drawn = move || usage.frame.with(|f| f.get(id).copied());
    let folder = move || drawn().is_some_and(|d| d.cell.folder);
    let place = move |pick: fn(f64, f64, f64, f64) -> f64| {
        drawn().map(|d| {
            let r = d.cell.rect;
            let h = if d.cell.folder { HEADER } else { r.h };
            format!("{:.1}px", pick(r.x, r.y, r.w, h))
        })
    };
    let size = move || usage.sizes.with(|s| format::bytes(s.bytes(id)));
    let dim = move || {
        let filters = usage.filters();
        Usage::dims(&filters, kind).then(|| "true".to_owned())
    };

    view! {
        column(
            class = "dusage-label",
            attr:data-kind = kind.key(),
            attr:data-folder = move || folder().then(|| "true".to_owned()),
            attr:data-dim = dim,
            style:left = move || place(|x, _, _, _| x),
            style:top = move || place(|_, y, _, _| y),
            style:width = move || place(|_, _, w, _| w),
            style:height = move || place(|_, _, _, h| h)
        ) {
            text(class = "dusage-label__name") {{name}}
            // The size shows only where it fits whole: a strut of no width starts its line, so a
            // size too wide for the cell wraps onto a second line, which the label cuts off.
            row(class = "dusage-label__fit") {
                box(class = "dusage-label__strut")
                text(class = "dusage-label__size") {{move || size()}}
            }
        }
    }
}
