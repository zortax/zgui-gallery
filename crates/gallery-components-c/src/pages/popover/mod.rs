//! The Popover page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::controlled::PopoverControlledProps;
use examples::demo::PopoverDemoProps;
use examples::dismissal::PopoverDismissalProps;
use examples::form::PopoverFormProps;
use examples::placement::PopoverPlacementProps;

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
        "Called when the popover opens or closes on its own."
    ),
    prop!("children", "Children", "—", "The trigger and the content."),
];

const CONTENT: &[PropDoc] = &[
    prop!(
        "placement",
        "Signal<Placement>",
        "Placement::BOTTOM",
        "Preferred position: Placement::new(Side, Align). Flips and shifts to stay in the window."
    ),
    prop!(
        "offset",
        "f32",
        "4.0",
        "The gap between the trigger and the panel, in pixels."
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
        "Classes merged after the panel's own (.zui-popover, 288 px wide)."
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
        "The popover content. Rebuilt on every open."
    ),
];

const PARTS: &[PropDoc] = &[
    prop!(
        "PopoverHeader",
        "Children",
        "—",
        "A column for the title and description."
    ),
    prop!(
        "PopoverTitle",
        "Children",
        "—",
        "The heading, at body size and medium weight."
    ),
    prop!(
        "PopoverDescription",
        "Children",
        "—",
        "A muted line under the title."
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
        "PopoverTrigger",
        "DialogTrigger",
        "—",
        "Toggles the popover. Takes variant, size, class and attrs."
    ),
    prop!(
        "PopoverClose",
        "DialogClose",
        "—",
        "Closes the popover. Variant defaults to Ghost; its on:click runs first."
    ),
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["Enter"],
        action: "On the trigger, opens or closes the popover.",
    },
    KeyDoc {
        keys: &["Space"],
        action: "On the trigger, opens or closes the popover.",
    },
    KeyDoc {
        keys: &["Tab"],
        action: "Moves focus within the popover.",
    },
    KeyDoc {
        keys: &["Shift+Tab"],
        action: "Moves focus back within the popover.",
    },
    KeyDoc {
        keys: &["Escape"],
        action: "Closes the popover and returns focus to the trigger.",
    },
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Popover",
            lead = "Displays rich content in a portal, triggered by a button.",
            trail = vec!["Components", "Overlays"],
            crates = vec!["zgui-ui::popover", "zgui-ui-primitives::Placement"]
        ) {
            Example(files = sources!["examples/demo.rs", "examples/demo.css"]) { PopoverDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
                Prose(text = "A popover does not dim the window or block scrolling, but it traps **Tab** while open and returns focus to the trigger when it closes.")
            }
            Section(title = "Examples") {
                Example(title = "Placement", description = "`Placement::new(Side, Align)` sets the side and alignment; `offset` sets the gap.", files = sources!["examples/placement.rs"]) {
                    PopoverPlacement()
                }
                Example(title = "Controlled", description = "Open state in a signal. `PopoverClose` closes it from inside.", files = sources!["examples/controlled.rs", "examples/popover.css"]) {
                    PopoverControlled()
                }
                Example(title = "Dismissal", description = "Turn off closing on an outside press or on Escape.", files = sources!["examples/dismissal.rs", "examples/popover.css"]) {
                    PopoverDismissal()
                }
                Example(title = "Form", description = "A small form. The Send button's on:click runs before the popover closes.", files = sources!["examples/form.rs", "examples/form.css"]) {
                    PopoverForm()
                }
            }
            Section(title = "API reference") {
                PropsTable(props = ROOT, caption = "Popover")
                PropsTable(props = CONTENT, caption = "PopoverContent")
                PropsTable(props = PARTS, caption = "PopoverHeader · PopoverTitle · PopoverDescription")
                PropsTable(props = ALIASES, caption = "PopoverTrigger · PopoverClose")
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
                Callout(kind = CalloutKind::Note, title = "Placement attributes") {
                    Prose(text = "`data-side` and `data-align` on the positioner report where the popover was placed, for styling arrows and slide-in directions.")
                }
                Callout(kind = CalloutKind::Tip, title = "Popover, tooltip or hover card") {
                    Prose(text = "Use a `Tooltip` to label a control, a `HoverCard` to preview content on hover, and a popover for anything the user interacts with.")
                }
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;
use zgui_ui_primitives::{Align, Placement, Side};

view! {
    Popover {
        PopoverTrigger(variant = ButtonVariant::Outline) {"Size"}
        PopoverContent(placement = Placement::new(Side::Bottom, Align::Start)) {
            PopoverHeader {
                PopoverTitle {"Dimensions"}
                PopoverDescription {"How large the frame is drawn."}
            }
            Input(placeholder = "100%", label = "Width")
            PopoverClose {"Done"}
        }
    }
}"#;
