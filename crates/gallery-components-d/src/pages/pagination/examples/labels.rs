use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn PaginationLabels() -> impl IntoView {
    view! {
        // `text` is the visible word, `label` what assistive technology announces.
        Pagination(label = "Seitennavigation") {
            PaginationContent {
                PaginationItem {
                    PaginationPrevious(text = "Zurück", label = "Vorherige Seite")
                }
                PaginationItem { PaginationLink(page = 1, current = true) {"1"} }
                PaginationItem { PaginationLink(page = 2) {"2"} }
                PaginationItem { PaginationLink(page = 3) {"3"} }
                PaginationItem { PaginationEllipsis(label = "Weitere Seiten") }
                PaginationItem { PaginationLink(page = 12) {"12"} }
                PaginationItem {
                    PaginationNext(text = "Weiter", label = "Nächste Seite")
                }
            }
        }
    }
}
