use zgui::prelude::*;
use zgui::{component, view};

use super::model::Table;

/// A table typeset as a paper sets one: rules above and below the head and at the foot, none
/// between the rows, and numbers aligned to the right.
#[component]
pub fn PaperTable(table: &'static Table) -> impl IntoView {
    let align = |i: usize| {
        let right = table.align.as_bytes().get(i) == Some(&b'r');
        Some(if right { "right" } else { "left" }.to_owned())
    };
    // The head and the last row carry the rules.
    let cells = move |row: &'static [&'static str], edge: Option<&'static str>| {
        row.iter()
            .enumerate()
            .map(|(i, cell)| {
                view! {
                    box(
                        class = "reader-td",
                        attr:data-align = align(i),
                        attr:data-edge = edge.map(str::to_owned)
                    ) {{*cell}}
                }
                .into_view()
            })
            .collect::<Vec<_>>()
    };
    let tracks = format!("repeat({}, auto)", table.head.len());
    view! {
        box(class = "reader-tab", style:grid-template-columns = {Some(tracks)}) {
            {{cells(table.head, Some("head"))}}
            {{table
                .rows
                .iter()
                .enumerate()
                .map(|(i, row)| cells(row, (i + 1 == table.rows.len()).then_some("last")))
                .collect::<Vec<_>>()}}
        }
    }
}
