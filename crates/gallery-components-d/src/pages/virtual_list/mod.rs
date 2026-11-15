//! The Virtual List page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::contacts::VirtualListContactsProps;
use examples::demo::VirtualListDemoProps;
use examples::dynamic::VirtualListDynamicProps;
use examples::jump::VirtualListJumpProps;
use examples::virtualize::VirtualizeGridProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const LIST: &[PropDoc] = &[
    prop!(
        "count",
        "Signal<usize>",
        "—",
        "The total number of rows, as a number or a signal. Required."
    ),
    prop!(
        "row",
        "Fn(usize) -> impl IntoView",
        "—",
        "Builds a row from its index. Called only for visible rows. Required."
    ),
    prop!(
        "row_size",
        "Signal<f32>",
        "32.0",
        "The row height in CSS pixels, exposed as --zui-virtual-row."
    ),
    prop!(
        "overscan",
        "usize",
        "4",
        "Extra rows built beyond each edge of the viewport, to avoid gaps during fast scrolling."
    ),
    prop!(
        "label",
        "Option<String>",
        "None",
        "The accessible name of the list."
    ),
    prop!(
        "node_ref",
        "Option<NodeRef>",
        "None",
        "Binds the scroll container, for scrolling it from outside."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the list's own. Give the list a height here."
    ),
    prop!(
        "attrs",
        "Attrs",
        "—",
        "Forwarded attributes, placed on the scroll container."
    ),
];

const VIRTUALIZE: &[PropDoc] = &[
    prop!(
        "Virtualize::new(viewport, rows, row_size, overscan)",
        "Virtualize",
        "—",
        "Tracks a scroll container (NodeRef) with rows rows (Signal<usize>) of row_size CSS pixels."
    ),
    prop!(
        ".window()",
        "VirtualWindow",
        "—",
        "The visible range (tracked): first, count, and lead and trail padding in CSS pixels."
    ),
    prop!(
        ".indices()",
        "Vec<usize>",
        "—",
        "The indices in the window, for a keyed for loop."
    ),
    prop!(
        ".window_untracked()",
        "VirtualWindow",
        "—",
        "Like window(), without tracking."
    ),
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Virtual List",
            lead = "A list of any length that only builds the visible rows.",
            trail = vec!["Components", "Data"],
            crates = vec!["zgui-ui::virtualize"]
        ) {
            Example(files = sources!["examples/demo.rs", "examples/demo.css"]) { VirtualListDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
                Callout(kind = CalloutKind::Note, title = "Fixed row height") {
                    Prose(text = "Rows are not measured. Every row is sized to `row_size`, so keep row content within that height.")
                }
            }
            Section(title = "Examples") {
                Example(
                    title = "Rich rows",
                    description = "10,000 contacts in 60px rows with a larger overscan.",
                    files = sources!["examples/contacts.rs", "examples/contacts.css"]
                ) { VirtualListContacts() }
                Example(
                    title = "Live count and row height",
                    description = "count and row_size as signals: add or clear rows and switch density.",
                    files = sources!["examples/dynamic.rs", "examples/dynamic.css"]
                ) { VirtualListDynamic() }
                Example(
                    title = "Jump to a row",
                    description = "node_ref and scroll_to jump to any of 50,000 rows.",
                    files = sources!["examples/jump.rs", "examples/jump.css"]
                ) { VirtualListJump() }
                Example(
                    title = "Virtualize, by hand",
                    description = "The Virtualize helper behind VirtualList, used for a 200,000-cell grid.",
                    files = sources!["examples/virtualize.rs", "examples/virtualize.css"]
                ) { VirtualizeGrid() }
            }
            Section(title = "API reference") {
                PropsTable(props = LIST, caption = "VirtualList")
                PropsTable(props = VIRTUALIZE, caption = "zgui_ui::virtualize::Virtualize")
            }
            Section(title = "Accessibility") {
                Callout(kind = CalloutKind::Note, title = "Positions") {
                    Prose(text = "The list is a `List`, and each row is a `ListItem` with its real position and the list's full length, so screen readers announce \"row 4,200 of 100,000\".")
                }
                Callout(kind = CalloutKind::Warning, title = "Focusable rows") {
                    Prose(text = "Rows outside the visible range are not mounted, so **Tab** cannot reach them. Lists with interactive rows need their own arrow-key navigation.")
                }
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

let lines = RwSignal::new_local(100_000_usize);

view! {
    VirtualList(
        count = lines,
        row_size = 28.0,
        label = "Log",
        class = "log",
        row = move |index: usize| view! { text {{format!("line {index}")}} }
    )
}

// .log { height: 360px; }"#;
