//! The Table page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::demo::TableDemoProps;
use examples::selection::TableSelectionProps;
use examples::sorting::TableSortingProps;
use examples::sticky::TableStickyProps;
use examples::users::TableUsersProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const TABLE: &[PropDoc] = &[
    prop!(
        "columns",
        "Signal<String>",
        "\"1fr\"",
        "A CSS grid track list with one track per column, such as \"100px 1fr 120px\"."
    ),
    prop!(
        "interactive",
        "bool",
        "false",
        "Announces a Grid instead of a Table, for interactive cells."
    ),
    prop!(
        "sticky_header",
        "bool",
        "false",
        "Keeps the header row visible while the container scrolls."
    ),
    prop!(
        "rows",
        "Option<Signal<usize>>",
        "None",
        "The full row count when only some rows are mounted. Set with columns_count."
    ),
    prop!(
        "columns_count",
        "Option<Signal<usize>>",
        "None",
        "The full column count. Set with rows."
    ),
    prop!(
        "label",
        "Option<String>",
        "None",
        "The accessible name. A TableCaption also names it visually."
    ),
    prop!(
        "labelled_by",
        "Option<NodeRef>",
        "None",
        "An element elsewhere that names the table."
    ),
    prop!(
        "node_ref",
        "Option<NodeRef>",
        "None",
        "Binds the grid element."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the table's own. The table is wrapped in a horizontally scrolling .zui-table-container."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
    prop!(
        "children",
        "Children",
        "—",
        "TableCaption, TableHeader, TableBody and TableFooter."
    ),
];

const SECTIONS: &[PropDoc] = &[
    prop!(
        "node_ref",
        "Option<NodeRef>",
        "None",
        "Binds the section element. TableCaption takes only class, attrs and children."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the section's own."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
    prop!(
        "children",
        "Children",
        "—",
        "TableRows. Sections and rows generate no box, so every cell is placed on the table's grid."
    ),
];

const ROW: &[PropDoc] = &[
    prop!(
        "index",
        "Option<Signal<usize>>",
        "None",
        "The row's zero-based position in the full table."
    ),
    prop!(
        "selected",
        "Option<Signal<bool>>",
        "None",
        "Highlights the row (data-selected) and announces it as selected."
    ),
    prop!(
        "node_ref",
        "Option<NodeRef>",
        "None",
        "Binds the row element."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the row's own."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
    prop!(
        "children",
        "Children",
        "—",
        "One TableHead or TableCell per column."
    ),
];

const HEAD: &[PropDoc] = &[
    prop!(
        "index",
        "Option<Signal<usize>>",
        "None",
        "The zero-based column index."
    ),
    prop!(
        "align",
        "CellAlign",
        "Start",
        "Start, Center or End. Use End for numbers."
    ),
    prop!(
        "sort",
        "Signal<ColumnSort>",
        "None",
        "None, Ascending or Descending. Sets data-sort and is announced. ColumnSort::next() cycles it."
    ),
    prop!(
        "node_ref",
        "Option<NodeRef>",
        "None",
        "Binds the header element."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the header's own."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
    prop!(
        "children",
        "Children",
        "—",
        "The column name, or a button that sorts it."
    ),
];

const CELL: &[PropDoc] = &[
    prop!(
        "index",
        "Option<Signal<usize>>",
        "None",
        "The zero-based column index."
    ),
    prop!("align", "CellAlign", "Start", "Start, Center or End."),
    prop!(
        "header",
        "bool",
        "false",
        "Marks the cell that names its row (a row header)."
    ),
    prop!(
        "node_ref",
        "Option<NodeRef>",
        "None",
        "Binds the cell element."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the cell's own."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
    prop!(
        "children",
        "Children",
        "—",
        "Text, badges, avatars or controls."
    ),
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Table",
            lead = "A table for presentational data, laid out on a single CSS grid.",
            trail = vec!["Components", "Data"],
            crates = vec!["zgui-ui::table"]
        ) {
            Example(files = sources!["examples/demo.rs", "examples/demo.css"]) { TableDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
                Prose(text = "For model-driven sorting, filtering, selection and paging, use `DataTable`.")
                PageLink(to = "data-table") {"Data Table →"}
            }
            Section(title = "Examples") {
                Example(
                    title = "Sorting",
                    description = "Header buttons cycle a sort signal, and TableHead's sort prop shows the direction.",
                    files = sources!["examples/sorting.rs", "examples/sorting.css"]
                ) { TableSorting() }
                Example(
                    title = "Row selection",
                    description = "Row checkboxes, a select-all checkbox with a mixed state, and TableRow's selected highlight.",
                    files = sources!["examples/selection.rs", "examples/selection.css"]
                ) { TableSelection() }
                Example(
                    title = "Sticky header",
                    description = "sticky_header keeps the header visible while the body scrolls.",
                    files = sources!["examples/sticky.rs", "examples/sticky.css"]
                ) { TableSticky() }
                Example(
                    title = "Rich cells",
                    description = "Avatars, badges, status dots and a row menu in the cells.",
                    files = sources!["examples/users.rs", "examples/users.css"]
                ) { TableUsers() }
            }
            Section(title = "API reference") {
                PropsTable(props = TABLE, caption = "Table")
                PropsTable(props = SECTIONS, caption = "TableHeader, TableBody, TableFooter (and TableCaption)")
                PropsTable(props = ROW, caption = "TableRow")
                PropsTable(props = HEAD, caption = "TableHead")
                PropsTable(props = CELL, caption = "TableCell")
            }
            Section(title = "Accessibility") {
                Callout(kind = CalloutKind::Note, title = "Table or grid") {
                    Prose(text = "Set `interactive = true` only when cells are operable and arrow keys move between them. The table is then announced as a `Grid`. Rows and columns carry their indices, so positions are announced correctly when only part of the table is mounted.")
                }
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

view! {
    Table(columns = "1fr 120px", label = "Invoices") {
        TableCaption {"A list of your recent invoices."}
        TableHeader {
            TableRow {
                TableHead(index = 0_usize) {"Invoice"}
                TableHead(index = 1_usize, align = CellAlign::End) {"Amount"}
            }
        }
        TableBody {
            TableRow(index = 0_usize) {
                TableCell(index = 0_usize, header = true) {"INV001"}
                TableCell(index = 1_usize, align = CellAlign::End) {"$250.00"}
            }
        }
    }
}"#;
