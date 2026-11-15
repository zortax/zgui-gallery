use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const ROWS: usize = 243;

#[component]
pub fn PaginationTableFooter() -> impl IntoView {
    install_stylesheet(
        "example-pagination-table-footer",
        include_str!("table_footer.css"),
    );
    let page = RwSignal::new_local(1_usize);
    let per_page = RwSignal::new_local("20".to_owned());
    let size = move || per_page.get().parse::<usize>().unwrap_or(20);
    let pages = move || ROWS.div_ceil(size());
    let first = move || page.get() == 1;
    let last = move || page.get() >= pages();

    view! {
        row(class = "pagination-footer") {
            text(class = "pagination-footer__selected") {"3 of 243 row(s) selected."}
            row(class = "pagination-footer__controls") {
                row(class = "pagination-footer__group") {
                    text {"Rows per page"}
                    Select(
                        value = per_page,
                        on_change = UnsyncCallback::new(move |_: String| page.set(1))
                    ) {
                        SelectTrigger(size = SelectTriggerSize::Sm, label = "Rows per page") {
                            SelectValue()
                        }
                        SelectContent {
                            SelectItem(value = "10") {"10"}
                            SelectItem(value = "20") {"20"}
                            SelectItem(value = "50") {"50"}
                            SelectItem(value = "100") {"100"}
                        }
                    }
                }
                text(class = "pagination-footer__page") {{move || {
                    format!("Page {} of {}", page.get(), pages())
                }}}
                Pagination(label = "Table pages", class = "pagination-footer__pager") {
                    PaginationContent {
                        PaginationItem {
                            Button(
                                variant = ButtonVariant::Outline,
                                size = ButtonSize::IconSm,
                                a11y:label = "First page",
                                disabled = Signal::derive_local(first),
                                on:click = move |_| page.set(1)
                            ) { Lucide(icon = lucide::CHEVRONS_LEFT) }
                        }
                        PaginationItem {
                            Button(
                                variant = ButtonVariant::Outline,
                                size = ButtonSize::IconSm,
                                a11y:label = "Previous page",
                                disabled = Signal::derive_local(first),
                                on:click = move |_| page.update(|n| *n -= 1)
                            ) { Lucide(icon = lucide::CHEVRON_LEFT) }
                        }
                        PaginationItem {
                            Button(
                                variant = ButtonVariant::Outline,
                                size = ButtonSize::IconSm,
                                a11y:label = "Next page",
                                disabled = Signal::derive_local(last),
                                on:click = move |_| page.update(|n| *n += 1)
                            ) { Lucide(icon = lucide::CHEVRON_RIGHT) }
                        }
                        PaginationItem {
                            Button(
                                variant = ButtonVariant::Outline,
                                size = ButtonSize::IconSm,
                                a11y:label = "Last page",
                                disabled = Signal::derive_local(last),
                                on:click = move |_| page.set(pages())
                            ) { Lucide(icon = lucide::CHEVRONS_RIGHT) }
                        }
                    }
                }
            }
        }
    }
}
