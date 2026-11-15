//! The Sheet page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::controlled::SheetControlledProps;
use examples::demo::SheetDemoProps;
use examples::filters::SheetFiltersProps;
use examples::navigation::SheetNavigationProps;
use examples::sides::SheetSidesProps;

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
        "Called when the sheet opens or closes on its own."
    ),
    prop!("children", "Children", "—", "The trigger and the content."),
];

const CONTENT: &[PropDoc] = &[
    prop!(
        "side",
        "SheetSide",
        "Right",
        "The edge it slides in from: Top, Right, Bottom or Left."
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
        "dismiss_control",
        "bool",
        "true",
        "Whether to show the close button in the corner."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the panel's own (.zui-sheet, with data-side)."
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
        "The sheet content. Rebuilt on every open."
    ),
];

const BANDS: &[PropDoc] = &[
    prop!(
        "SheetHeader",
        "Children",
        "—",
        "Padded header for the title and description."
    ),
    prop!(
        "SheetFooter",
        "Children",
        "—",
        "Padded footer at the bottom. Stacks controls in a column."
    ),
    prop!(
        "SheetTitle",
        "Children",
        "—",
        "The heading. Names the sheet to assistive technology."
    ),
    prop!(
        "SheetDescription",
        "Children",
        "—",
        "The line under the title. Describes the sheet to assistive technology."
    ),
    prop!(
        "class / attrs",
        "Classes / Attrs",
        "—",
        "Every part merges classes and forwards attributes."
    ),
];

const ALIASES: &[PropDoc] = &[
    prop!(
        "SheetTrigger",
        "DialogTrigger",
        "—",
        "Toggles the sheet. Takes variant, size, class and attrs."
    ),
    prop!(
        "SheetClose",
        "DialogClose",
        "—",
        "Closes the sheet. Variant defaults to Ghost; its on:click runs first."
    ),
    prop!(
        "SheetDismiss",
        "attrs",
        "—",
        "The corner close button, for placing it yourself when dismiss_control = false."
    ),
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["Enter"],
        action: "On the trigger, opens the sheet.",
    },
    KeyDoc {
        keys: &["Space"],
        action: "On the trigger, opens the sheet.",
    },
    KeyDoc {
        keys: &["Tab"],
        action: "Moves focus within the sheet.",
    },
    KeyDoc {
        keys: &["Shift+Tab"],
        action: "Moves focus back within the sheet.",
    },
    KeyDoc {
        keys: &["Escape"],
        action: "Closes the sheet and restores focus.",
    },
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Sheet",
            lead = "Extends the Dialog to display content that complements the main content of the screen.",
            trail = vec!["Components", "Overlays"],
            crates = vec!["zgui-ui::sheet"]
        ) {
            Example(files = sources!["examples/demo.rs", "examples/sheet.css"]) { SheetDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
                Prose(text = "A sheet is a dialog attached to an edge of the window. The panel has no padding; `SheetHeader` and `SheetFooter` pad themselves, so give content between them the same inset.")
            }
            Section(title = "Examples") {
                Example(title = "Sides", description = "`side` on `SheetContent` picks the edge.", files = sources!["examples/sides.rs", "examples/sheet.css"]) {
                    SheetSides()
                }
                Example(title = "Navigation", description = "A left sheet as a navigation menu. Each link is a `SheetClose`.", files = sources!["examples/navigation.rs", "examples/navigation.css", "examples/sheet.css"]) {
                    SheetNavigation()
                }
                Example(title = "Controlled", description = "One sheet shared by a list. Clicking a row selects it and opens the sheet.", files = sources!["examples/controlled.rs", "examples/controlled.css", "examples/sheet.css"]) {
                    SheetControlled()
                }
                Example(title = "Form with explicit answers", description = "A wider sheet that closes only through its footer buttons or Escape.", files = sources!["examples/filters.rs", "examples/filters.css", "examples/sheet.css"]) {
                    SheetFilters()
                }
            }
            Section(title = "API reference") {
                PropsTable(props = ROOT, caption = "Sheet")
                PropsTable(props = CONTENT, caption = "SheetContent")
                PropsTable(props = BANDS, caption = "SheetHeader · SheetFooter · SheetTitle · SheetDescription")
                PropsTable(props = ALIASES, caption = "SheetTrigger · SheetClose · SheetDismiss")
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
                Callout(kind = CalloutKind::Tip, title = "Sheet or drawer") {
                    Prose(text = "A `Drawer` is a bottom sheet with rounded corners and a grab handle. Use a sheet for side panels and a drawer for short actions on narrow windows.")
                }
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

view! {
    Sheet {
        SheetTrigger(variant = ButtonVariant::Outline) {"Details"}
        SheetContent(side = SheetSide::Right) {
            SheetHeader {
                SheetTitle {"Invoice 4471"}
                SheetDescription {"Issued 3 March, due 17 March."}
            }
            SheetFooter { SheetClose {"Close"} }
        }
    }
}"#;
