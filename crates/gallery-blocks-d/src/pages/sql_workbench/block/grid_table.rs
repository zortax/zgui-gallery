use std::rc::Rc;

use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui::virtualize::Virtualize;

use super::answer::ResultSet;
use super::grid::ROW;
use super::grid_head::GridHeadProps;
use super::grid_keys::grid_key;
use super::grid_row::GridRowProps;
use super::workbench::Workbench;

/// One result as a `Table` whose body only builds the rows on screen.
///
/// `DataTable` would virtualise this too, but its cells are text; this grid's cells are views
/// (a NULL token, right-aligned figures, a selection), so it composes `Table` with `Virtualize`
/// the way `DataTable` does inside. The scroll container is a box around the table: the table
/// is as wide as its columns, the header and the row numbers stick to the box's edges, and two
/// spacers stand in for the rows that are not built, so the scrollbar is the length of all of
/// them. The box scrolls on both axes at all times, so neither gutter comes and goes.
#[component]
pub fn GridTable(bench: Workbench, set: Rc<ResultSet>) -> impl IntoView {
    let grid = bench.grid;
    let toasts = use_toaster();
    let total = Signal::derive_local(move || grid.order.with(|o| o.len()));
    let seen = Virtualize::new(grid.port, total, ROW, 6);
    let tracks = Signal::derive_local(move || grid.tracks());
    let heads = set
        .columns
        .iter()
        .enumerate()
        .map(|(col, column)| {
            view! { GridHead(grid = grid, col = col, column = column.clone()) }.into_view()
        })
        .collect::<Vec<_>>();
    let lead = move || Some(format!("{}px", seen.window().lead));
    let trail = move || Some(format!("{}px", seen.window().trail));
    let width = set.columns.len() + 1;

    view! {
        box(
            node_ref = grid.port,
            class = "sqlw-port",
            tabindex = Focus::Sequential,
            a11y:label = {format!("Rows of {}", set.source)},
            a11y:description = "Arrows move the cell, Shift extends the selection, Ctrl+C copies it",
            on:key_down = move |ev| {
                if grid_key(grid, toasts, ev) {
                    ev.prevent_default();
                    ev.stop_propagation();
                }
            }
        ) {
            Table(
                columns = tracks,
                interactive = true,
                sticky_header = true,
                rows = total,
                columns_count = Signal::stored_local(width),
                label = {format!("Rows of {}", set.source)},
                class = "sqlw-grid"
            ) {
                TableHeader {
                    TableRow {
                        TableHead(index = 0_usize, align = CellAlign::End, class = "sqlw-corner") {"#"}
                        {heads}
                    }
                }
                TableBody {
                    box(class = "sqlw-spacer", a11y:hidden = true, style:height = lead)
                    for index in move || seen.indices(), key = |i: &usize| *i {
                        GridRow(grid = grid, set = Rc::clone(&set), index = index)
                    }
                    box(class = "sqlw-spacer", a11y:hidden = true, style:height = trail)
                }
            }
        }
    }
}
