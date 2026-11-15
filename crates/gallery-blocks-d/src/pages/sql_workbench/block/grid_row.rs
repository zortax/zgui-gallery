use std::rc::Rc;

use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::answer::ResultSet;
use super::grid::{Cell, Grid};
use super::grid_cell::CellValueProps;

/// The row at display position `index`, which shows whichever result row is there now.
///
/// The position is narrowed to a row with a memo, so a sort rebuilds the values in the cells
/// and nothing else: the row, its cells and their listeners stay. The row's cells are items of
/// the table's one grid, so every cell of a column has the column's width.
#[component]
pub fn GridRow(grid: Grid, set: Rc<ResultSet>, index: usize) -> impl IntoView {
    let id = Memo::new(move |_| grid.order.with(|o| o.get(index).copied()));
    let cells = set
        .columns
        .iter()
        .enumerate()
        .map(|(col, column)| {
            let set = Rc::clone(&set);
            let cell = Cell { row: index, col };
            let align = if column.ty.is_number() {
                CellAlign::End
            } else {
                CellAlign::Start
            };
            view! {
                TableCell(
                    index = col + 1,
                    align = align,
                    class = "sqlw-cell",
                    attr:data-sel = move || grid.cell_state(cell),
                    on:pointer_down = move |ev| {
                        if ev.primary || ev.button == Some(PointerButton::Secondary) {
                            grid.press(cell, ev.modifiers.shift());
                            grid.port.focus();
                        }
                    }
                ) {
                    {move || id.get().map(|id| {
                        let value = set.rows[id as usize][col].clone();
                        view! { CellValue(value = value) }.into_view()
                    })}
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>();

    view! {
        TableRow(index = index + 1) {
            TableCell(index = 0_usize, align = CellAlign::End, class = "sqlw-rownum") {
                {(index + 1).to_string()}
            }
            {cells}
        }
    }
}
