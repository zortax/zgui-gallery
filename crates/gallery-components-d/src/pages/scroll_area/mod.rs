//! The Scroll Area page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::both::ScrollAreaBothProps;
use examples::controlled::ScrollAreaControlledProps;
use examples::demo::ScrollAreaDemoProps;
use examples::horizontal::ScrollAreaHorizontalProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const AREA: &[PropDoc] = &[
    prop!(
        "orientation",
        "Orientation",
        "Vertical",
        "Which scrollbars to provide: Vertical, Horizontal or Both. From zgui_ui_primitives."
    ),
    prop!(
        "label",
        "Option<String>",
        "None",
        "The accessible name of the scroll view."
    ),
    prop!(
        "node_ref",
        "Option<NodeRef>",
        "None",
        "Binds the outer element (not the scrolling viewport)."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the area's own. Size the area here; the viewport fills it."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
    prop!(
        "children",
        "Children",
        "—",
        "The scrolling content. Give horizontal content width: max-content."
    ),
];

const BAR: &[PropDoc] = &[
    prop!(
        "orientation",
        "Orientation",
        "Vertical",
        "The bar's axis. ScrollArea adds its own bars."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the bar's own."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["Tab"],
        action: "Moves through the content's controls, then to the scrollbar if the content overflows.",
    },
    KeyDoc {
        keys: &["↓", "↑", "→", "←"],
        action: "Scrolls the focused scrollbar by a line (40px).",
    },
    KeyDoc {
        keys: &["PageDown", "PageUp"],
        action: "Scrolls by a viewport.",
    },
    KeyDoc {
        keys: &["Home", "End"],
        action: "Scrolls to the start or the end.",
    },
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Scroll Area",
            lead = "A scrolling region with accessible, keyboard-operable scrollbars.",
            trail = vec!["Components", "Layout"],
            crates = vec!["zgui-ui::scroll_area"]
        ) {
            Example(files = sources!["examples/demo.rs", "examples/demo.css"]) { ScrollAreaDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
                Prose(text = "Every scrolling box already draws a scrollbar. `ScrollArea` adds an accessible scroll view and scrollbars that can be focused and operated with the keyboard.")
            }
            Section(title = "Examples") {
                Example(
                    title = "Horizontal",
                    description = "Orientation::Horizontal for a row wider than its frame.",
                    files = sources!["examples/horizontal.rs", "examples/horizontal.css"]
                ) { ScrollAreaHorizontal() }
                Example(
                    title = "Both directions",
                    description = "Orientation::Both for a sheet wider and taller than its frame.",
                    files = sources!["examples/both.rs", "examples/both.css"]
                ) { ScrollAreaBoth() }
                Example(
                    title = "Reading progress",
                    description = "ScrollAreaContext tracks the scroll position and scrolls to an offset, from a toolbar outside the area.",
                    files = sources!["examples/controlled.rs", "examples/controlled.css"]
                ) { ScrollAreaControlled() }
            }
            Section(title = "API reference") {
                PropsTable(props = AREA, caption = "ScrollArea")
                PropsTable(props = BAR, caption = "ScrollBar")
                Prose(text = "Inside the area, `ScrollAreaContext::current()` (in `zgui_ui::scroll_area`) provides `position()` (offset, content size and scrollport in device pixels), `viewport()` and `scroll_to(orientation, offset)`.")
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
                Callout(kind = CalloutKind::Note, title = "Accessibility") {
                    Prose(text = "The area is a `ScrollView`. Each bar is a `ScrollBar` with an orientation, a value range and `controls` set to the viewport. Bars leave the tab order when there is nothing to scroll.")
                }
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

view! {
    ScrollArea(label = "Tags", class = "tags") {
        column {
            text {"v1.2.0-beta.50"}
            text {"v1.2.0-beta.49"}
        }
    }
}

// .tags { height: 288px; }"#;
