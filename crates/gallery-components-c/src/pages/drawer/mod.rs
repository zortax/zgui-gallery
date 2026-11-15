//! The Drawer page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::controlled::DrawerControlledProps;
use examples::demo::DrawerDemoProps;
use examples::directions::DrawerDirectionsProps;
use examples::scrollable::DrawerScrollableProps;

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
        "Called when the drawer opens or closes on its own."
    ),
    prop!("children", "Children", "—", "The trigger and the content."),
];

const CONTENT: &[PropDoc] = &[
    prop!(
        "direction",
        "SheetSide",
        "Bottom",
        "The edge it slides in from. Top and Bottom round their inner corners and centre the header."
    ),
    prop!(
        "handle",
        "bool",
        "true",
        "Whether to show the grab handle. Bottom drawers only."
    ),
    prop!(
        "dismiss_on_outside_press",
        "Signal<bool>",
        "true",
        "Whether clicking outside closes it."
    ),
    prop!(
        "dismiss_on_escape",
        "Signal<bool>",
        "true",
        "Whether Escape closes it."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the panel's own (.zui-sheet.zui-drawer, with data-side)."
    ),
    prop!(
        "attrs",
        "Attrs",
        "—",
        "Forwarded to the panel."
    ),
    prop!(
        "children",
        "ChildrenFn",
        "—",
        "The drawer content. Rebuilt on every open."
    ),
];

const HANDLE: &[PropDoc] = &[
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after its own (.zui-drawer__handle)."
    ),
    prop!(
        "attrs",
        "Attrs",
        "—",
        "Forwarded attributes. Decorative and hidden from assistive technology."
    ),
];

const ALIASES: &[PropDoc] = &[
    prop!(
        "DrawerTrigger",
        "DialogTrigger",
        "—",
        "Toggles the drawer. Takes variant, size, class and attrs."
    ),
    prop!(
        "DrawerClose",
        "DialogClose",
        "—",
        "Closes the drawer. Variant defaults to Ghost."
    ),
    prop!(
        "DrawerHeader",
        "SheetHeader",
        "—",
        "Padded header, centred for top and bottom drawers."
    ),
    prop!(
        "DrawerTitle",
        "SheetTitle",
        "—",
        "Names the drawer to assistive technology."
    ),
    prop!(
        "DrawerDescription",
        "SheetDescription",
        "—",
        "Describes the drawer to assistive technology."
    ),
    prop!(
        "DrawerFooter",
        "SheetFooter",
        "—",
        "Padded footer for controls."
    ),
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["Enter"],
        action: "On the trigger, opens the drawer.",
    },
    KeyDoc {
        keys: &["Space"],
        action: "On the trigger, opens the drawer.",
    },
    KeyDoc {
        keys: &["Tab"],
        action: "Moves focus within the drawer.",
    },
    KeyDoc {
        keys: &["Shift+Tab"],
        action: "Moves focus back within the drawer.",
    },
    KeyDoc {
        keys: &["Escape"],
        action: "Closes the drawer and restores focus.",
    },
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Drawer",
            lead = "A panel that slides up from the bottom of the window.",
            trail = vec!["Components", "Overlays"],
            crates = vec!["zgui-ui::drawer"]
        ) {
            Example(files = sources!["examples/demo.rs", "examples/demo.css"]) { DrawerDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
                Prose(text = "A `Sheet` from the bottom edge with rounded top corners and a grab handle. The header, title, description and footer are the sheet's parts.")
            }
            Section(title = "Examples") {
                Example(title = "Directions", description = "A drawer from each edge with `direction`.", files = sources!["examples/directions.rs"]) {
                    DrawerDirections()
                }
                Example(title = "Controlled", description = "Open state in a signal, closed from inside after a choice.", files = sources!["examples/controlled.rs", "examples/controlled.css"]) {
                    DrawerControlled()
                }
                Example(title = "Scrollable content", description = "Long content in a `ScrollArea`. Drawers are at most 80% of the window height. `handle = false` hides the grab handle.", files = sources!["examples/scrollable.rs", "examples/scrollable.css"]) {
                    DrawerScrollable()
                }
            }
            Section(title = "API reference") {
                PropsTable(props = ROOT, caption = "Drawer")
                PropsTable(props = CONTENT, caption = "DrawerContent")
                PropsTable(props = HANDLE, caption = "DrawerHandle")
                PropsTable(props = ALIASES, caption = "Re-exported parts")
                row(class = "doc-row") { PageLink(to = "sheet") {"Sheet API reference"} }
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
                Callout(kind = CalloutKind::Note, title = "The handle does not drag") {
                    Prose(text = "`DrawerHandle` is decorative and hidden from assistive technology. Close the drawer with a button, Escape or a click outside.")
                }
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

view! {
    Drawer {
        DrawerTrigger(variant = ButtonVariant::Outline) {"Share"}
        DrawerContent {
            DrawerHeader {
                DrawerTitle {"Share this invoice"}
                DrawerDescription {"Anyone with the link can read it."}
            }
            DrawerFooter { DrawerClose {"Done"} }
        }
    }
}"#;
