use zgui::prelude::*;
use zgui::{component, view};

use super::console::Console;
use super::search::runs;

/// A message on one line, with every match of the search highlighted.
///
/// The runs are inline `text` children of one block box, so they flow as one line of text and
/// the box's `text-overflow: ellipsis` cuts the whole message, highlights included.
#[component]
pub fn Message(console: Console, text: String) -> impl IntoView {
    let needle = Memo::new(move |_| console.query.with(|q| q.to_ascii_lowercase()));
    let parts = move || {
        let needle = needle.get();
        let runs = if needle.is_empty() {
            vec![(text.clone(), false)]
        } else {
            runs(&text, &needle)
        };
        runs.into_iter()
            .map(|(run, hit)| {
                view! { text(class = "logcon-run", attr:data-hit = hit.then(|| "true".to_owned())) {{run}} }
                    .into_view()
            })
            .collect::<Vec<_>>()
    };

    view! {
        box(class = "logcon-row__message") {{move || parts()}}
    }
}
