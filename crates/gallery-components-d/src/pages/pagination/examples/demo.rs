use zgui::prelude::*;
use zgui::reactive::LocalStorage;
use zgui::{component, view};
use zgui_ui::pagination::{Slot, page_window};
use zgui_ui::prelude::*;

const RESULTS: usize = 200;
const PER_PAGE: usize = 10;
const PAGES: usize = RESULTS / PER_PAGE;

#[component]
pub fn PaginationDemo() -> impl IntoView {
    install_stylesheet("example-pagination-demo", include_str!("demo.css"));
    let page = RwSignal::new_local(7_usize);
    // page_window decides which numbers and gaps fit in 7 slots. A gap is keyed by its position,
    // a page by its number, so links that stay visible keep their focus.
    let slots = move || {
        page_window(page.get(), PAGES, 7)
            .into_iter()
            .enumerate()
            .map(|(at, slot)| match slot {
                Slot::Page(n) => (n as isize, slot),
                Slot::Gap => (-(at as isize), slot),
            })
            .collect::<Vec<_>>()
    };

    view! {
        column(class = "pagination-demo") {
            text(class = "pagination-demo__summary") {{move || {
                let first = (page.get() - 1) * PER_PAGE + 1;
                format!("Showing {first}–{} of {RESULTS} results", first + PER_PAGE - 1)
            }}}
            Pagination {
                PaginationContent {
                    PaginationItem {
                        PaginationPrevious(
                            disabled = Signal::derive_local(move || page.get() == 1),
                            on:click = move |_| page.update(|n| *n = n.saturating_sub(1).max(1))
                        )
                    }
                    for slot in move || slots(), key = |slot: &(isize, Slot)| slot.0 {
                        PaginationItem { PageSlot(entry = slot.1, page = page) }
                    }
                    PaginationItem {
                        PaginationNext(
                            disabled = Signal::derive_local(move || page.get() == PAGES),
                            on:click = move |_| page.update(|n| *n = (*n + 1).min(PAGES))
                        )
                    }
                }
            }
        }
    }
}

#[component]
fn PageSlot(entry: Slot, page: RwSignal<usize, LocalStorage>) -> impl IntoView {
    match entry {
        Slot::Gap => AnyView::new(view! { PaginationEllipsis() }),
        Slot::Page(n) => AnyView::new(view! {
            PaginationLink(
                page = n,
                current = Signal::derive_local(move || page.get() == n),
                on:click = move |_| page.set(n)
            ) {{n.to_string()}}
        }),
    }
}
