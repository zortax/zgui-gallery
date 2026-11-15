use zgui::prelude::*;
use zgui::{component, view};

use super::sunburst::{LINE, Name};
use super::tree::Id;
use super::usage::Usage;

/// One segment's name, centred on the segment and turned to follow its ring.
#[component]
pub fn SunName(usage: Usage, id: Id, names: Memo<Vec<Name>>) -> impl IntoView {
    let node = usage.tree_untracked().node(id).clone();
    let kind = node.kind;
    let place = move || names.with(|n| n.iter().find(|n| n.id == id).copied());
    let px = move |pick: fn(&Name) -> f64| place().map(|n| format!("{:.1}px", pick(&n)));
    let dim = move || Usage::dims(&usage.filters(), kind).then(|| "true".to_owned());

    view! {
        text(
            class = "dusage-sunname",
            attr:data-kind = kind.key(),
            attr:data-dim = dim,
            style:left = move || px(|n| n.centre.x - n.width / 2.0),
            style:top = move || px(|n| n.centre.y - LINE / 2.0),
            style:width = move || px(|n| n.width),
            style:transform = move || place().map(|n| format!("rotate({:.4}rad)", n.turn))
        ) {
            {node.name}
        }
    }
}
