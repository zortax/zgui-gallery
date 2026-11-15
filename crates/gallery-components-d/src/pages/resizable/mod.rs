//! The Resizable page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::demo::ResizableDemoProps;
use examples::handle::ResizableWithHandleProps;
use examples::ide::ResizableIdeProps;
use examples::vertical::ResizableVerticalProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const GROUP: &[PropDoc] = &[
    prop!(
        "direction",
        "Orientation",
        "Horizontal",
        "Horizontal lays panels in a row, Vertical in a column. From zgui_ui_primitives."
    ),
    prop!(
        "on_change",
        "Option<UnsyncCallback<Vec<f64>>>",
        "None",
        "Called with every panel's size in percent after each drag or key press."
    ),
    prop!(
        "label",
        "Option<String>",
        "None",
        "The accessible name of the group."
    ),
    prop!(
        "node_ref",
        "Option<NodeRef>",
        "None",
        "Binds the group element."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the group's own. The group fills its parent."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
    prop!(
        "children",
        "Children",
        "—",
        "ResizablePanels with ResizableHandles between them."
    ),
];

const PANEL: &[PropDoc] = &[
    prop!(
        "default_size",
        "f64",
        "0.0",
        "Initial size in percent of the group. Sizes that do not sum to 100 are adjusted."
    ),
    prop!(
        "min_size",
        "f64",
        "0.0",
        "Minimum size in percent."
    ),
    prop!(
        "max_size",
        "f64",
        "100.0",
        "Maximum size in percent."
    ),
    prop!(
        "min_pixels",
        "f64",
        "0.0",
        "Minimum size in CSS pixels, enforced as the group resizes."
    ),
    prop!(
        "label",
        "Option<String>",
        "None",
        "The accessible name of the panel."
    ),
    prop!(
        "node_ref",
        "Option<NodeRef>",
        "None",
        "Binds the panel element."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the panel's own."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
    prop!(
        "children",
        "Children",
        "—",
        "The panel's content, or another group."
    ),
];

const HANDLE: &[PropDoc] = &[
    prop!(
        "step",
        "f64",
        "5.0",
        "How far one arrow key moves the divider, in percentage points."
    ),
    prop!(
        "with_handle",
        "bool",
        "false",
        "Draws a visible grip on the divider."
    ),
    prop!(
        "label",
        "Option<String>",
        "None",
        "The accessible name of the divider."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the divider's own."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["Tab"],
        action: "Moves focus to the next divider.",
    },
    KeyDoc {
        keys: &["←", "→"],
        action: "Moves a divider in a horizontal group by step.",
    },
    KeyDoc {
        keys: &["↑", "↓"],
        action: "Moves a divider in a vertical group by step.",
    },
    KeyDoc {
        keys: &["Home", "End"],
        action: "Sets the panel before the divider to its minimum or maximum size.",
    },
    KeyDoc {
        keys: &["Enter"],
        action: "Collapses the panel before the divider, or restores it.",
    },
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Resizable",
            lead = "Accessible resizable panel groups and layouts with keyboard support.",
            trail = vec!["Components", "Layout"],
            crates = vec!["zgui-ui::resizable"]
        ) {
            Example(files = sources!["examples/demo.rs", "examples/demo.css"]) { ResizableDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
            }
            Section(title = "Examples") {
                Example(
                    title = "Vertical",
                    description = "direction = Orientation::Vertical stacks the panels.",
                    files = sources!["examples/vertical.rs", "examples/vertical.css"]
                ) { ResizableVertical() }
                Example(
                    title = "Handle",
                    description = "with_handle = true draws a grip; min_size and max_size bound the drag.",
                    files = sources!["examples/handle.rs", "examples/handle.css"]
                ) { ResizableWithHandle() }
                Example(
                    title = "Editor layout",
                    description = "Nested groups, a pixel minimum with min_pixels, and on_change reporting sizes.",
                    files = sources!["examples/ide.rs", "examples/ide.css"]
                ) { ResizableIde() }
            }
            Section(title = "API reference") {
                PropsTable(props = GROUP, caption = "ResizablePanelGroup")
                PropsTable(props = PANEL, caption = "ResizablePanel")
                PropsTable(props = HANDLE, caption = "ResizableHandle")
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
                Callout(kind = CalloutKind::Tip, title = "Percentages") {
                    Prose(text = "Panel sizes are percentages of the group, so proportions are kept when the window resizes. Use `min_pixels` for a fixed minimum width.")
                }
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

view! {
    ResizablePanelGroup(label = "Mail") {
        ResizablePanel(default_size = 30.0, min_size = 15.0) { text {"Inbox"} }
        ResizableHandle(label = "Resize the message list")
        ResizablePanel(default_size = 70.0) { text {"The message"} }
    }
}"#;
