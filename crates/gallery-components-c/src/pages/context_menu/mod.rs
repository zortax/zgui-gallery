//! The Context Menu page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::canvas::ContextMenuCanvasProps;
use examples::controlled::ContextMenuControlledProps;
use examples::demo::ContextMenuDemoProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const ROOT: &[PropDoc] = &[
    prop!(
        "open",
        "Binding<bool>",
        "Unbound",
        "Whether it is open. A writable signal is kept in sync; with Binding::controlled the caller applies every change."
    ),
    prop!(
        "default_open",
        "bool",
        "false",
        "Whether it starts open, when uncontrolled."
    ),
    prop!(
        "on_open_change",
        "Option<UnsyncCallback<bool>>",
        "None",
        "Called when the menu opens or closes on its own (right-click, long press, a choice, Escape)."
    ),
    prop!(
        "children",
        "Children",
        "—",
        "The trigger region and the content."
    ),
];

const TRIGGER: &[PropDoc] = &[
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the region's own (.zui-context-menu__area)."
    ),
    prop!(
        "attrs",
        "Attrs",
        "—",
        "Forwarded to the region."
    ),
    prop!(
        "children",
        "Children",
        "—",
        "The area that opens the menu on right-click or long press. Content inside can read ContextMenuPlace::current()."
    ),
];

const CONTENT: &[PropDoc] = &[
    prop!(
        "placement",
        "Signal<Placement>",
        "Bottom, Start",
        "Position relative to the pointer. Flips when there is no room."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the menu's own (.zui-menu)."
    ),
    prop!(
        "attrs",
        "Attrs",
        "—",
        "Forwarded to the menu surface."
    ),
    prop!(
        "children",
        "ChildrenFn",
        "—",
        "Menu parts. Rebuilt on every open."
    ),
];

const PLACE: &[PropDoc] = &[
    prop!(
        "ContextMenuPlace::current()",
        "Option<ContextMenuPlace>",
        "—",
        "The enclosing trigger's handle, available to any component inside it."
    ),
    prop!(
        "open_at",
        "Point<CssPx, Css>",
        "—",
        "Opens the menu at a point in window CSS pixels, for example from a button or a key."
    ),
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["Shift+F10"],
        action: "Opens the menu, if the region handles it with ContextMenuPlace::open_at (see the demo).",
    },
    KeyDoc {
        keys: &["Menu"],
        action: "The context menu key. Handled the same way.",
    },
    KeyDoc {
        keys: &["↓", "↑"],
        action: "Moves between items, wrapping at the ends.",
    },
    KeyDoc {
        keys: &["→", "←"],
        action: "Opens or closes a submenu.",
    },
    KeyDoc {
        keys: &["Enter", "Space"],
        action: "Chooses the focused item.",
    },
    KeyDoc {
        keys: &["A–Z"],
        action: "Typeahead to the next matching item.",
    },
    KeyDoc {
        keys: &["Escape"],
        action: "Closes the menu and restores focus.",
    },
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Context Menu",
            lead = "Displays a menu to the user, such as a set of actions or functions, triggered by a right click.",
            trail = vec!["Components", "Menus"],
            crates = vec!["zgui-ui::context_menu", "zgui-ui::menu"]
        ) {
            Example(files = sources!["examples/demo.rs", "examples/context_menu.css"]) { ContextMenuDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
                Prose(text = "The menu opens at the pointer. Its items are the shared menu parts.")
                row(class = "doc-row") { PageLink(to = "menu") {"Menu Parts"} }
            }
            Section(title = "Examples") {
                Example(title = "Checkboxes and radios", description = "Checkbox items that keep the menu open, inset labels and a radio group.", files = sources!["examples/canvas.rs", "examples/canvas.css"]) {
                    ContextMenuCanvas()
                }
                Example(title = "Controlled", description = "Open state in a signal, with `on_open_change` and `on_select`.", files = sources!["examples/controlled.rs", "examples/controlled.css"]) {
                    ContextMenuControlled()
                }
            }
            Section(title = "API reference") {
                PropsTable(props = ROOT, caption = "ContextMenu")
                PropsTable(props = TRIGGER, caption = "ContextMenuTrigger")
                PropsTable(props = CONTENT, caption = "ContextMenuContent")
                PropsTable(props = PLACE, caption = "ContextMenuPlace")
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
                Callout(kind = CalloutKind::Warning, title = "Provide another way") {
                    Prose(text = "Right-click and long press are hard to discover. Make every action reachable another way too, such as a visible button (**More actions** on the file card) or a key handled with `ContextMenuPlace::open_at`.")
                }
                Callout(kind = CalloutKind::Note, title = "Right-click and long press") {
                    Prose(text = "The trigger opens on a secondary click and on the platform's context-menu request, which touch screens send on long press.")
                }
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

view! {
    ContextMenu {
        ContextMenuTrigger {
            box(class = "canvas") {"Right-click here"}
        }
        ContextMenuContent {
            MenuItem(shortcut = "Ctrl+V") {"Paste"}
            MenuSeparator()
            MenuItem(destructive = true) {"Clear"}
        }
    }
}"#;
