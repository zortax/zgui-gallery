//! The Data Table page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::controlled::DataTableControlledProps;
use examples::demo::DataTableDemoProps;
use examples::filter::DataTableFilterProps;
use examples::sorting::DataTableSortingProps;
use examples::virtualized::DataTableVirtualizedProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const TABLE: &[PropDoc] = &[
    prop!(
        "rows",
        "Signal<Vec<T>>",
        "—",
        "All rows. Pass an RwSignal to change them later. Required."
    ),
    prop!(
        "columns",
        "Vec<Column<T>>",
        "—",
        "The columns in display order. Required."
    ),
    prop!(
        "row_id",
        "Fn(&T) -> String",
        "—",
        "A stable id per row. Selection is tracked by id. Required."
    ),
    prop!(
        "selectable",
        "bool",
        "false",
        "Adds a checkbox column, a select-all checkbox and a selection count. The table is then announced as a Grid."
    ),
    prop!(
        "filterable",
        "bool",
        "false",
        "Adds a search box above the table."
    ),
    prop!(
        "row_match",
        "Option<RowMatch<T>>",
        "None",
        "Rc<dyn Fn(&T, &str) -> bool> that decides whether a row matches the search. Defaults to matching any cell's text."
    ),
    prop!(
        "page_size",
        "usize",
        "0",
        "Rows per page, with a pager below. Zero shows every row."
    ),
    prop!(
        "virtualized",
        "bool",
        "false",
        "Builds only the rows in view. Overrides page_size."
    ),
    prop!(
        "row_size",
        "f32",
        "40.0",
        "The row height in CSS pixels, used for virtualisation."
    ),
    prop!(
        "body_height",
        "Option<f32>",
        "None",
        "The body's scroll height in CSS pixels. Needed for virtualisation."
    ),
    prop!(
        "resizable",
        "bool",
        "true",
        "Lets columns be resized by dragging or with ← and →."
    ),
    prop!(
        "empty",
        "String",
        "\"No results.\"",
        "Shown when no rows match the filter."
    ),
    prop!(
        "label",
        "Option<String>",
        "None",
        "The accessible name. Also used in the search placeholder (\"Search …\")."
    ),
    prop!(
        "on_model",
        "UnsyncCallback<DataModel<T>>",
        "None",
        "Receives the DataModel when the table is built, for driving it from outside."
    ),
    prop!(
        "node_ref",
        "Option<NodeRef>",
        "None",
        "Binds the scrolling grid element."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the table's own."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
];

const COLUMN: &[PropDoc] = &[
    prop!(
        "Column::new(key, header, cell)",
        "Column<T>",
        "—",
        "A column with a key (used in the sort state), a header and a Fn(&T) -> String for its cells."
    ),
    prop!(
        ".sortable_by(order)",
        "Fn(&T, &T) -> Ordering",
        "unsortable",
        "Makes the header a sort button. Compares rows directly, so numbers and dates sort correctly."
    ),
    prop!(
        ".sized(track)",
        "impl Into<String>",
        "\"1fr\"",
        "The column's CSS grid track, for example \"120px\" or \"2fr\"."
    ),
    prop!(
        ".aligned(align)",
        "CellAlign",
        "Start",
        "Aligns header and cells: Start, Center or End."
    ),
];

const MODEL: &[PropDoc] = &[
    prop!(
        "sort()",
        "SortState",
        "—",
        "The sort: SortState { key: Option<String>, direction: ColumnSort }."
    ),
    prop!(
        "set_sort(state)",
        "SortState",
        "—",
        "Sets the sort, for example one restored from settings."
    ),
    prop!(
        "press_header(key)",
        "&str",
        "—",
        "Advances a column's sort, like pressing its header."
    ),
    prop!("filter()", "String", "—", "The search text."),
    prop!(
        "set_filter(text)",
        "impl Into<String>",
        "—",
        "Sets the search text. The page is clamped to the remaining rows."
    ),
    prop!(
        "ordered()",
        "Vec<T>",
        "—",
        "The filtered rows, in sort order."
    ),
    prop!(
        "page_rows()",
        "Vec<T>",
        "—",
        "The rows of the current page."
    ),
    prop!("total()", "usize", "—", "The number of filtered rows."),
    prop!(
        "selection()",
        "Vec<String>",
        "—",
        "The ids of the selected rows, across all pages."
    ),
    prop!(
        "selected_count()",
        "usize",
        "—",
        "The number of selected rows."
    ),
    prop!(
        "set_selected(row, chosen)",
        "(&T, bool)",
        "—",
        "Selects or deselects one row."
    ),
    prop!("toggle_selected(row)", "&T", "—", "Toggles one row's selection."),
    prop!(
        "set_all_selected(chosen)",
        "bool",
        "—",
        "Selects or deselects all filtered rows."
    ),
    prop!(
        "all_selected()",
        "Checked",
        "—",
        "Yes, No or Mixed, for a select-all checkbox."
    ),
    prop!(
        "page()",
        "Page",
        "—",
        "The current page: zero-based index and size."
    ),
    prop!(
        "page_count()",
        "usize",
        "—",
        "The number of pages, at least one."
    ),
    prop!(
        "go_to_page(index)",
        "usize",
        "—",
        "Shows a page, clamped to the last."
    ),
    prop!(
        "next_page() / previous_page()",
        "()",
        "—",
        "Steps the pager, stopping at either end."
    ),
    prop!(
        "set_page_size(size)",
        "usize",
        "—",
        "Sets rows per page, keeping the first visible row on screen."
    ),
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["Tab"],
        action: "Moves through the search box, the sort buttons, the column grips, the row checkboxes and the pager.",
    },
    KeyDoc {
        keys: &["Enter", "Space"],
        action: "Sorts by the focused header (ascending, then descending), or toggles the focused checkbox.",
    },
    KeyDoc {
        keys: &["←", "→"],
        action: "Narrows or widens the column whose grip is focused.",
    },
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Data Table",
            lead = "A model-driven table with sorting, filtering, row selection, column resizing, paging and virtualisation.",
            trail = vec!["Components", "Data"],
            crates = vec!["zgui-ui::data_table"]
        ) {
            Example(files = sources!["examples/demo.rs", "examples/demo.css"]) { DataTableDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
                Prose(text = "Cells are text. For badges, avatars or buttons in cells, use a `Table`.")
                PageLink(to = "table") {"Table →"}
            }
            Section(title = "Examples") {
                Example(
                    title = "Sorting and resizing",
                    description = "sortable_by compares rows, so versions and dates sort correctly. Drag a header edge to resize a column.",
                    files = sources!["examples/sorting.rs", "examples/sorting.css"]
                ) { DataTableSorting() }
                Example(
                    title = "Custom filter",
                    description = "A row_match that understands status:pending and over:1000, with a custom empty message.",
                    files = sources!["examples/filter.rs", "examples/filter.css"]
                ) { DataTableFilter() }
                Example(
                    title = "Driven from outside",
                    description = "on_model exposes the DataModel to an external search box, bulk selection, a reset button and a rows-per-page Select.",
                    files = sources!["examples/controlled.rs", "examples/controlled.css"]
                ) { DataTableControlled() }
                Example(
                    title = "Virtualized, 10,000 rows",
                    description = "virtualized = true builds only the visible rows. Sorting, filtering and selection still apply to all rows.",
                    files = sources!["examples/virtualized.rs", "examples/virtualized.css"]
                ) { DataTableVirtualized() }
            }
            Section(title = "API reference") {
                PropsTable(props = TABLE, caption = "DataTable<T>")
                PropsTable(props = COLUMN, caption = "Column<T>")
                PropsTable(props = MODEL, caption = "DataModel<T> (from on_model)")
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
                Callout(kind = CalloutKind::Note, title = "Accessibility") {
                    Prose(text = "The table reports its full row and column count, so a virtualised table is announced with all its rows. Rows carry their real index and sortable headers their direction. The selection count is a polite live region.")
                }
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

#[derive(Clone)]
struct Payment { id: String, email: String, cents: u64 }

let rows = RwSignal::new_local(payments());
let columns = vec![
    Column::new("email", "Email", |p: &Payment| p.email.clone())
        .sortable_by(|a: &Payment, b: &Payment| a.email.cmp(&b.email)),
    Column::new("amount", "Amount", |p: &Payment| format!("${:.2}", p.cents as f64 / 100.0))
        .aligned(CellAlign::End)
        .sized("120px")
        .sortable_by(|a: &Payment, b: &Payment| a.cents.cmp(&b.cents)),
];

view! {
    DataTable(
        rows = rows,
        columns = columns,
        row_id = |p: &Payment| p.id.clone(),
        label = "payments",
        selectable = true,
        filterable = true,
        page_size = 10_usize
    )
}"#;
