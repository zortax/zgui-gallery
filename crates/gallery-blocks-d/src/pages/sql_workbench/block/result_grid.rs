use zgui::prelude::*;
use zgui::{component, view};

use super::grid_table::GridTableProps;
use super::workbench::Workbench;

/// The rows of the last result. Each result builds a grid of its own, because its columns are
/// its own.
#[component]
pub fn ResultGrid(bench: Workbench) -> impl IntoView {
    let grid = bench.grid;

    view! {
        box(class = "sqlw-gridhost sqlw-dim") {
            {move || grid.data.get().map(|set| view! { GridTable(bench = bench, set = set) }.into_view())}
        }
    }
}
