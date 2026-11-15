//! The SQL Workbench block.

mod block;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use block::sql_workbench::SqlWorkbenchProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const FILES: &[SourceFile] = sources![
    "block/sql_workbench.rs",
    "block/workbench.rs",
    "block/run.rs",
    "block/arrive.rs",
    "block/queries.rs",
    "block/runner.rs",
    "block/grid.rs",
    "block/grid_select.rs",
    "block/export.rs",
    "block/tree.rs",
    "block/tree_walk.rs",
    "block/schema.rs",
    "block/highlight.rs",
    "block/toolbar.rs",
    "block/tool_button.rs",
    "block/run_button.rs",
    "block/history.rs",
    "block/history_item.rs",
    "block/explorer.rs",
    "block/tree_filter.rs",
    "block/tree_list.rs",
    "block/tree_row.rs",
    "block/tree_icon.rs",
    "block/tree_menu.rs",
    "block/consoles.rs",
    "block/console_tab.rs",
    "block/console_editor.rs",
    "block/results.rs",
    "block/result_summary.rs",
    "block/export_menu.rs",
    "block/result_grid.rs",
    "block/grid_table.rs",
    "block/grid_head.rs",
    "block/grid_row.rs",
    "block/grid_cell.rs",
    "block/grid_keys.rs",
    "block/messages.rs",
    "block/message_row.rs",
    "block/plan_view.rs",
    "block/plan_line.rs",
    "block/status_bar.rs",
    "block/lexer.rs",
    "block/parser.rs",
    "block/clauses.rs",
    "block/ast.rs",
    "block/execute.rs",
    "block/query.rs",
    "block/resolve.rs",
    "block/plan.rs",
    "block/canned.rs",
    "block/answer.rs",
    "block/value.rs",
    "block/clock.rs",
    "block/catalog.rs",
    "block/database.rs",
    "block/generate.rs",
    "block/billing.rs",
    "block/people.rs",
    "block/rng.rs",
    "block/data.rs",
    "block/block.css",
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "SQL Workbench",
            lead = "A Postgres client with a database explorer, query consoles, cancellable \
                    statements, a virtualized grid of ten thousand rows, server messages and query \
                    plans.",
            trail = vec!["Blocks", "Developer"],
            wide = true
        ) {
            Example(files = FILES, center = false, padded = false, height = "760px") {
                SqlWorkbench()
            }
            Section(title = "Built with") {
                row(class = "doc-row") {
                    PageLink(to = "table") {"Table"}
                    PageLink(to = "data-table") {"Data Table"}
                    PageLink(to = "virtual-list") {"Virtual List"}
                    PageLink(to = "tabs") {"Tabs"}
                    PageLink(to = "resizable") {"Resizable"}
                    PageLink(to = "context-menu") {"Context Menu"}
                    PageLink(to = "dropdown-menu") {"Dropdown Menu"}
                    PageLink(to = "popover") {"Popover"}
                    PageLink(to = "input-group") {"Input Group"}
                    PageLink(to = "button") {"Button"}
                    PageLink(to = "tooltip") {"Tooltip"}
                    PageLink(to = "toast") {"Toast"}
                    PageLink(to = "spinner") {"Spinner"}
                    PageLink(to = "kbd") {"Kbd"}
                }
                Prose(text = "Queries run against a small in-process SQL engine on a worker thread \
                    through `blocking`. The consoles are zgui-editor views highlighted with \
                    `set_highlights`, since zgui-editor has no SQL grammar.")
            }
        }
    }
}
