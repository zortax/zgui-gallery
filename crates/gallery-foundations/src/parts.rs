//! Small building blocks the foundations pages share.

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

/// A reference table with headings of its own. The first `code` columns are set as inline code,
/// the rest as prose.
#[component]
pub(crate) fn RefTable(
    /// The grid template of the columns.
    columns: &'static str,
    /// The column headings.
    head: &'static [&'static str],
    /// The rows, one string per column.
    rows: &'static [&'static [&'static str]],
    /// How many leading columns hold code.
    #[prop(default = 1)]
    code: usize,
    /// What the table is about, for assistive technology.
    #[prop(into)]
    label: String,
) -> impl IntoView {
    view! {
        column(class = "doc-table") {
            Table(columns = columns, label = label) {
                TableHeader {
                    TableRow {
                        {head
                            .iter()
                            .enumerate()
                            .map(|(index, name)| {
                                view! { TableHead(index = index) {{*name}} }.into_view()
                            })
                            .collect::<Vec<_>>()}
                    }
                }
                TableBody {
                    {rows
                        .iter()
                        .enumerate()
                        .map(|(row, cells)| {
                            view! {
                                TableRow(index = row) {
                                    {cells
                                        .iter()
                                        .enumerate()
                                        .map(|(index, cell)| cell_view(index, cell, index < code))
                                        .collect::<Vec<_>>()}
                                }
                            }
                            .into_view()
                        })
                        .collect::<Vec<_>>()}
                }
            }
        }
    }
}

/// One cell: code or prose.
fn cell_view(index: usize, cell: &'static str, code: bool) -> AnyView {
    if code {
        AnyView::new(view! {
            TableCell(index = index, header = index == 0) {
                text(class = "doc-code doc-code--name") {{cell}}
            }
        })
    } else {
        AnyView::new(view! {
            TableCell(index = index) {
                Prose(text = cell, class = "doc-table__text")
            }
        })
    }
}
