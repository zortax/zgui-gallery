use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn PaginationSimple() -> impl IntoView {
    view! {
        Pagination {
            PaginationContent {
                PaginationItem { PaginationPrevious() }
                PaginationItem { PaginationLink(page = 1) {"1"} }
                PaginationItem { PaginationLink(page = 2, current = true) {"2"} }
                PaginationItem { PaginationLink(page = 3) {"3"} }
                PaginationItem { PaginationEllipsis() }
                PaginationItem { PaginationNext() }
            }
        }
    }
}
