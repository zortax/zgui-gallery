//! The Spreadsheet block.

mod block;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use block::spreadsheet::SpreadsheetProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const FILES: &[SourceFile] = sources![
    "block/spreadsheet.rs",
    "block/book.rs",
    "block/navigate.rs",
    "block/edge_scroll.rs",
    "block/point.rs",
    "block/edit.rs",
    "block/title_bar.rs",
    "block/toolbar.rs",
    "block/tool_button.rs",
    "block/fill_colour.rs",
    "block/formula_bar.rs",
    "block/grid.rs",
    "block/grid_keys.rs",
    "block/column_header.rs",
    "block/grid_row.rs",
    "block/grid_cell.rs",
    "block/hashes.rs",
    "block/selection_layer.rs",
    "block/cell_editor.rs",
    "block/sheet_tabs.rs",
    "block/status_bar.rs",
    "block/addr.rs",
    "block/model.rs",
    "block/value.rs",
    "block/formula.rs",
    "block/eval.rs",
    "block/format.rs",
    "block/fill.rs",
    "block/data.rs",
    "block/block.css",
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Spreadsheet",
            lead = "A three-sheet budget: a virtualized grid of a thousand rows with formulas, range \
                    selection, in-cell editing, a fill handle and resizable columns.",
            trail = vec!["Blocks", "Productivity"],
            wide = true
        ) {
            Example(files = FILES, center = false, padded = false, height = "760px") {
                Spreadsheet()
            }
            Section(title = "Built with") {
                row(class = "doc-row") {
                    PageLink(to = "data-table") {"Data Table"}
                    PageLink(to = "input") {"Input"}
                    PageLink(to = "select") {"Select"}
                    PageLink(to = "toggle") {"Toggle"}
                    PageLink(to = "toggle-group") {"Toggle Group"}
                    PageLink(to = "popover") {"Popover"}
                    PageLink(to = "tooltip") {"Tooltip"}
                    PageLink(to = "button") {"Button"}
                }
                Prose(text = "Formulas go through a small recursive-descent parser that supports \
                    `SUM`, `AVG`, `MIN`, `MAX`, `COUNT` and references to other sheets.")
            }
        }
    }
}
