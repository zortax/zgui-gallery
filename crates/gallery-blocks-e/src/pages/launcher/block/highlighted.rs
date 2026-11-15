use zgui::prelude::*;
use zgui::{component, view};

use super::fuzzy::runs;

/// One line of text with the characters a search matched picked out.
///
/// The runs are inline `text` children of one block box, so they flow as one line and the
/// box's `text-overflow: ellipsis` cuts the whole title, highlights included.
#[component]
pub fn Highlighted(
    #[prop(into)] text: String,
    hits: Signal<Vec<usize>, LocalStorage>,
    #[prop(into, optional)] class: Classes,
) -> impl IntoView {
    let parts = move || {
        hits.with(|hits| runs(&text, hits))
            .into_iter()
            .map(|(run, hit)| {
                view! { text(class = "launcher-run", attr:data-hit = hit.then(|| "true".to_owned())) {{run}} }
                    .into_view()
            })
            .collect::<Vec<_>>()
    };

    view! {
        box(class = "launcher-line", class = class) {{move || parts()}}
    }
}
