//! The Icon Browser page: every vendored Lucide icon, searchable, with copyable usage.

mod detail;
mod grid;
mod state;

use gallery_kit::icons::{LucideProps, lucide};
use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_ui::prelude::*;

use detail::IconDetailProps;
use grid::{GridLayout, IconGridProps};
use state::{ALL_CATEGORIES, Browser, category_counts, category_label, grouped};

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

#[component]
fn Page() -> impl IntoView {
    install_stylesheet(
        "gallery-foundations-icon-browser",
        include_str!("icon_browser.css"),
    );
    let browser = Browser::new();
    let layout = GridLayout::new();

    view! {
        DocPage(
            title = "Icon Browser",
            lead = "All 1,666 vendored Lucide icons. Search by name or tag, filter by category \
                    and copy the constant or a snippet.",
            trail = vec!["Tools"],
            crates = vec!["gallery-kit::icons::lucide", "zgui-ui::virtualize"],
            wide = true
        ) {
            column(
                class = "ib",
                var:--gallery-icon-stroke = move || Some(format!("{:.2}px", browser.stroke.get())),
                on:key_down = layout.keys(browser)
            ) {
                Toolbar(browser = browser)
                row(class = "ib__body") {
                    IconGrid(browser = browser, layout = layout)
                    IconDetail(browser = browser)
                }
            }
        }
    }
}

/// Search, category, size and stroke.
#[component]
fn Toolbar(browser: Browser) -> impl IntoView {
    let search = NodeRef::new();
    // Focus the search field once it exists, so typing starts a search straight away.
    let focusing = RenderEffect::new(move |done: Option<bool>| {
        if done != Some(true) && search.get().is_some() {
            search.focus();
            return true;
        }
        done.unwrap_or(false)
    });
    on_cleanup_local(move || drop(focusing));
    let current = lucide::ALL.iter().filter(|entry| !entry.deprecated).count();

    let count = move || {
        let total = if browser.deprecated.get() {
            lucide::ALL.len()
        } else {
            current
        };
        let shown = browser.matches.with(Vec::len);
        if shown == total && browser.query.with(String::is_empty) {
            format!("{} icons", grouped(total))
        } else {
            format!("{} of {} icons", grouped(shown), grouped(total))
        }
    };

    view! {
        column(class = "ib-toolbar") {
            InputGroup(class = "ib-toolbar__search") {
                InputGroupAddon {
                    Lucide(icon = lucide::SEARCH)
                }
                InputGroupInput(
                    value = browser.query,
                    node_ref = search,
                    placeholder = "Search by name or tag: arrow, cloud, heart, chart…",
                    a11y:label = "Search icons"
                )
                InputGroupAddon(align = InputGroupAddonAlign::InlineEnd) {
                    text(class = "ib-toolbar__hint") {"↑ ↓ move the selection"}
                }
            }
            row(class = "ib-toolbar__controls") {
                CategorySelect(browser = browser)
                ToggleGroup(
                    value = browser.size,
                    variant = ToggleVariant::Outline,
                    size = ToggleSize::Sm,
                    label = "Preview size"
                ) {
                    ToggleGroupItem(value = "16") {"16"}
                    ToggleGroupItem(value = "20") {"20"}
                    ToggleGroupItem(value = "24") {"24"}
                    ToggleGroupItem(value = "32") {"32"}
                }
                row(class = "ib-toolbar__stroke") {
                    Lucide(icon = lucide::PEN_LINE)
                    Slider(
                        value = browser.stroke,
                        min = 0.75,
                        max = 3.0,
                        step = 0.25,
                        label = "Stroke width"
                    )
                    text(class = "ib-toolbar__value") {
                        {move || format!("{:.2}", browser.stroke.get())}
                    }
                }
                row(class = "ib-toolbar__deprecated") {
                    Switch(checked = browser.deprecated, a11y:label = "Show deprecated icons")
                    text {"Deprecated"}
                }
                spacer()
                text(class = "ib-toolbar__count", a11y:live = zgui::vocab::Live::Polite) {
                    {count}
                }
            }
        }
    }
}

/// The category filter.
#[component]
fn CategorySelect(browser: Browser) -> impl IntoView {
    view! {
        Select(value = browser.category) {
            SelectTrigger(
                label = "Category",
                size = SelectTriggerSize::Sm,
                class = "ib-toolbar__category"
            ) {
                SelectValue()
            }
            SelectContent(class = "ib-toolbar__categories") {
                CategoryItems()
            }
        }
    }
}

/// The options, built inside a component of their own because the list is rebuilt whenever it
/// opens.
#[component]
fn CategoryItems() -> impl IntoView {
    let counts = category_counts();
    view! {
        SelectItem(value = ALL_CATEGORIES, text = "All categories") {"All categories"}
        SelectSeparator()
        SelectGroup {
            {counts
                .into_iter()
                .map(|(category, count)| {
                    let label = category_label(category);
                    view! {
                        SelectItem(value = category, text = label.clone()) {
                            text(class = "ib-option__name") {{label}}
                            text(class = "ib-option__count") {{count.to_string()}}
                        }
                    }
                    .into_view()
                })
                .collect::<Vec<_>>()}
        }
    }
}
