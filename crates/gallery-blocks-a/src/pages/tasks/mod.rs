//! The Task Table block.

mod block;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use block::tasks::TasksBlockProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Task Table",
            lead = "An issue tracker with search, faceted filters, sortable columns, selection, \
                row actions and pagination.",
            trail = vec!["Blocks", "Application"],
            wide = true
        ) {
            Example(
                files = sources![
                    "block/tasks.rs",
                    "block/toolbar.rs",
                    "block/facet_filter.rs",
                    "block/task_table.rs",
                    "block/row_actions.rs",
                    "block/pagination.rs",
                    "block/data.rs",
                    "block/block.css",
                ],
                center = false,
                padded = false,
                height = "760px"
            ) {
                TasksBlock()
            }
            Section(title = "Built with") {
                row(class = "doc-row") {
                    PageLink(to = "data-table") {"Data Table"}
                    PageLink(to = "table") {"Table"}
                    PageLink(to = "command") {"Command"}
                    PageLink(to = "popover") {"Popover"}
                    PageLink(to = "dropdown-menu") {"Dropdown Menu"}
                    PageLink(to = "checkbox") {"Checkbox"}
                    PageLink(to = "select") {"Select"}
                    PageLink(to = "badge") {"Badge"}
                }
                Prose(text = "Sorting, search, selection and paging come from the `DataModel` used \
                    by `DataTable`. The rows are drawn with `Table` parts so cells can hold \
                    badges, icons and menus.")
            }
        }
    }
}
