use zgui::prelude::*;
use zgui::reactive::LocalStorage;
use zgui::{component, view};
use zgui_ui::pagination::{Slot, page_window};
use zgui_ui::prelude::*;

const PAGES: usize = 50;

#[component]
pub fn PaginationWindow() -> impl IntoView {
    install_stylesheet("example-pagination-window", include_str!("window.css"));
    let page = RwSignal::new_local(25_usize);
    let width = RwSignal::new_local(vec!["7".to_owned()]);
    let slots = move || {
        width
            .get()
            .first()
            .and_then(|s| s.parse().ok())
            .unwrap_or(7)
    };
    let window = move || page_window(page.get(), PAGES, slots());
    let links = move || {
        window()
            .into_iter()
            .map(|slot| slot_view(slot, page))
            .collect::<Vec<_>>()
    };
    let back = move |_: &mut EventCx<'_, events::Click>| page.update(|n| *n = (*n - 1).max(1));
    let on = move |_: &mut EventCx<'_, events::Click>| page.update(|n| *n = (*n + 1).min(PAGES));

    view! {
        column(class = "pagination-window") {
            row(class = "pagination-window__controls") {
                text {"Slots"}
                ToggleGroup(value = width, variant = ToggleVariant::Outline, label = "Slots") {
                    ToggleGroupItem(value = "5") {"5"}
                    ToggleGroupItem(value = "7") {"7"}
                    ToggleGroupItem(value = "9") {"9"}
                    ToggleGroupItem(value = "11") {"11"}
                }
            }
            Pagination {
                PaginationContent {
                    PaginationItem { PaginationPrevious(on:click = back) }
                    {links}
                    PaginationItem { PaginationNext(on:click = on) }
                }
            }
            text(class = "pagination-window__slots") {{move || format!("{:?}", window())}}
        }
    }
}

fn slot_view(slot: Slot, page: RwSignal<usize, LocalStorage>) -> AnyView {
    AnyView::new(match slot {
        Slot::Gap => AnyView::new(view! { PaginationItem { PaginationEllipsis() } }),
        Slot::Page(n) => AnyView::new(view! {
            PaginationItem {
                PaginationLink(
                    page = n,
                    current = Signal::derive_local(move || page.get() == n),
                    on:click = move |_| page.set(n)
                ) {{n.to_string()}}
            }
        }),
    })
}
