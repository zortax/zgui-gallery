//! The Pagination page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::demo::PaginationDemoProps;
use examples::labels::PaginationLabelsProps;
use examples::simple::PaginationSimpleProps;
use examples::table_footer::PaginationTableFooterProps;
use examples::window::PaginationWindowProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const PAGINATION: &[PropDoc] = &[
    prop!(
        "label",
        "String",
        "\"Pagination\"",
        "The accessible name of the navigation region."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the pager's own."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
    prop!("children", "Children", "—", "One PaginationContent."),
];

const CONTENT: &[PropDoc] = &[
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the row's own."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
    prop!("children", "Children", "—", "PaginationItems."),
];

const ITEM: &[PropDoc] = &[
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the item's own."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
    prop!(
        "children",
        "Children",
        "—",
        "A link, Previous, Next, an ellipsis or any control."
    ),
];

const LINK: &[PropDoc] = &[
    prop!(
        "page",
        "Option<usize>",
        "None",
        "The page number, announced as \"Page n\"."
    ),
    prop!(
        "current",
        "Signal<bool>",
        "false",
        "Marks the current page. Sets data-current=\"true\" and announces it as current."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the link's own."
    ),
    prop!(
        "attrs",
        "Attrs",
        "—",
        "Forwarded attributes and listeners. Go to the page in on:click."
    ),
    prop!("children", "Children", "—", "Usually the number."),
];

const ENDS: &[PropDoc] = &[
    prop!(
        "disabled",
        "Signal<bool>",
        "false",
        "Disables the control, for example on the first or last page."
    ),
    prop!(
        "label",
        "String",
        "\"Previous page\" / \"Next page\"",
        "The accessible name."
    ),
    prop!(
        "text",
        "String",
        "\"Previous\" / \"Next\"",
        "The visible word beside the chevron."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the control's own."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes and listeners."),
];

const ELLIPSIS: &[PropDoc] = &[
    prop!(
        "label",
        "String",
        "\"More pages\"",
        "The accessible name of the gap."
    ),
    prop!("class", "Classes", "—", "Classes merged after its own."),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
];

const WINDOW: &[PropDoc] = &[
    prop!(
        "current",
        "usize",
        "—",
        "The current page, one-based. Clamped into range."
    ),
    prop!("pages", "usize", "—", "The number of pages."),
    prop!(
        "slots",
        "usize",
        "—",
        "The number of positions available, at least 5. Returns a Vec<Slot> of Slot::Page(n) and Slot::Gap."
    ),
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["Tab"],
        action: "Moves through Previous, the page links and Next.",
    },
    KeyDoc {
        keys: &["Enter", "Space"],
        action: "Activates the focused link.",
    },
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Pagination",
            lead = "Pagination with page navigation, next and previous links.",
            trail = vec!["Components", "Navigation"],
            crates = vec!["zgui-ui::pagination"]
        ) {
            Example(files = sources!["examples/demo.rs", "examples/demo.css"]) { PaginationDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
            }
            Section(title = "Examples") {
                Example(
                    title = "Static",
                    description = "Parts written by hand for a fixed set of pages.",
                    files = sources!["examples/simple.rs"]
                ) { PaginationSimple() }
                Example(
                    title = "Page window",
                    description = "page_window(current, pages, slots) computes which page numbers and gaps to show.",
                    files = sources!["examples/window.rs", "examples/window.css"]
                ) { PaginationWindow() }
                Example(
                    title = "Table footer",
                    description = "Icon buttons in PaginationItems and a rows-per-page Select.",
                    files = sources!["examples/table_footer.rs", "examples/table_footer.css"]
                ) { PaginationTableFooter() }
                Example(
                    title = "Localised",
                    description = "text and label set the visible words and accessible names.",
                    files = sources!["examples/labels.rs"]
                ) { PaginationLabels() }
            }
            Section(title = "API reference") {
                PropsTable(props = PAGINATION, caption = "Pagination")
                PropsTable(props = CONTENT, caption = "PaginationContent")
                PropsTable(props = ITEM, caption = "PaginationItem")
                PropsTable(props = LINK, caption = "PaginationLink")
                PropsTable(props = ENDS, caption = "PaginationPrevious / PaginationNext")
                PropsTable(props = ELLIPSIS, caption = "PaginationEllipsis")
                PropsTable(props = WINDOW, caption = "zgui_ui::pagination::page_window")
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
                Callout(kind = CalloutKind::Note, title = "Accessibility") {
                    Prose(text = "The pager is a `Navigation` region containing a list. Each link is named \"Page n\" and the current one is announced as current. The ellipsis is announced by its `label`.")
                }
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

let page = RwSignal::new_local(2_usize);

view! {
    Pagination {
        PaginationContent {
            PaginationItem { PaginationPrevious(on:click = move |_| page.update(|n| *n -= 1)) }
            PaginationItem { PaginationLink(page = 1) {"1"} }
            PaginationItem { PaginationLink(page = 2, current = true) {"2"} }
            PaginationItem { PaginationEllipsis() }
            PaginationItem { PaginationNext(on:click = move |_| page.update(|n| *n += 1)) }
        }
    }
}"#;
