//! The Dialog page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::controlled::DialogControlledProps;
use examples::custom_close::DialogCustomCloseProps;
use examples::demo::DialogDemoProps;
use examples::dismissal::DialogDismissalProps;
use examples::guard::DialogGuardProps;
use examples::nested::DialogNestedProps;
use examples::scrollable::DialogScrollableProps;
use examples::styled::DialogStyledProps;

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
        "Called when the dialog opens or closes on its own (trigger, Escape, outside click, close button)."
    ),
    prop!(
        "children",
        "Children",
        "—",
        "The trigger and the content."
    ),
];

const TRIGGER: &[PropDoc] = &[
    prop!(
        "variant",
        "ButtonVariant",
        "Default",
        "The button style of the trigger."
    ),
    prop!(
        "size",
        "ButtonSize",
        "Md",
        "The button size of the trigger."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the button's own."
    ),
    prop!(
        "attrs",
        "Attrs",
        "—",
        "Forwarded attributes and listeners. The trigger also carries aria-expanded and aria-haspopup."
    ),
    prop!("children", "Children", "—", "The label."),
];

const CONTENT: &[PropDoc] = &[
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
        "Classes merged after the surface's own (.zui-dialog)."
    ),
    prop!(
        "attrs",
        "Attrs",
        "—",
        "Forwarded to the surface."
    ),
    prop!(
        "children",
        "ChildrenFn",
        "—",
        "The dialog content. Built on open, dropped after the exit animation."
    ),
];

const PARTS: &[PropDoc] = &[
    prop!(
        "DialogHeader",
        "Children",
        "—",
        "A column for the title and description."
    ),
    prop!(
        "DialogTitle",
        "Children",
        "—",
        "The heading. Names the dialog to assistive technology."
    ),
    prop!(
        "DialogDescription",
        "Children",
        "—",
        "The line under the title. Describes the dialog to assistive technology."
    ),
    prop!(
        "class / attrs",
        "Classes / Attrs",
        "—",
        "Every part merges classes and forwards attributes."
    ),
];

const FOOTER: &[PropDoc] = &[
    prop!(
        "close_control",
        "bool",
        "false",
        "Appends an outline Close button."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the row's own."
    ),
    prop!(
        "children",
        "Children",
        "—",
        "The buttons, aligned to the end."
    ),
];

const CLOSE: &[PropDoc] = &[
    prop!("variant", "ButtonVariant", "Ghost", "The button style."),
    prop!("size", "ButtonSize", "Md", "The button size."),
    prop!(
        "on:click",
        "listener",
        "—",
        "Runs before the dialog closes."
    ),
    prop!("children", "Children", "—", "The label."),
];

const DISMISS: &[PropDoc] = &[prop!(
    "attrs",
    "Attrs",
    "—",
    "Forwarded attributes. Place it yourself to keep the corner button when dismiss_control = false."
)];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["Enter"],
        action: "On the trigger, opens the dialog.",
    },
    KeyDoc {
        keys: &["Space"],
        action: "On the trigger, opens the dialog.",
    },
    KeyDoc {
        keys: &["Tab"],
        action: "Moves to the next focusable element, wrapping inside the dialog.",
    },
    KeyDoc {
        keys: &["Shift+Tab"],
        action: "Moves to the previous focusable element, wrapping inside the dialog.",
    },
    KeyDoc {
        keys: &["Escape"],
        action: "Closes the dialog and returns focus to the trigger. A menu or select open inside it closes first.",
    },
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Dialog",
            lead = "A window overlaid on the page that renders the content underneath inert.",
            trail = vec!["Components", "Overlays"],
            crates = vec!["zgui-ui::dialog"]
        ) {
            Example(files = sources!["examples/demo.rs"]) { DialogDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
                Prose(text = "`Dialog` renders no element of its own. It shares the open state through context, so a `DialogClose` anywhere inside can close it.")
            }
            Section(title = "Examples") {
                Example(title = "Controlled", description = "Open state in a signal. `on_open_change` only fires for changes the dialog makes itself.", files = sources!["examples/controlled.rs"]) {
                    DialogControlled()
                }
                Example(title = "Dismissal", description = "Turn off closing by outside click, Escape or the corner button.", files = sources!["examples/dismissal.rs"]) {
                    DialogDismissal()
                }
                Example(title = "Overlays inside a dialog", description = "A select and a dropdown menu inside a dialog. Escape closes the innermost one first.", files = sources!["examples/nested.rs"]) {
                    DialogNested()
                }
                Example(title = "Confirm before closing", description = "`Binding::controlled` lets the caller refuse a close, here to confirm discarding a draft.", files = sources!["examples/guard.rs"]) {
                    DialogGuard()
                }
                Example(title = "Custom close button", description = "No corner button; the footer has its own Close.", files = sources!["examples/custom_close.rs", "examples/custom_close.css"]) {
                    DialogCustomClose()
                }
                Example(title = "Scrollable content", description = "Long content in a `ScrollArea` between a fixed header and footer.", files = sources!["examples/scrollable.rs", "examples/scrollable.css"]) {
                    DialogScrollable()
                }
                Example(title = "Custom styles", description = "A class that widens the dialog and sets surface tokens.", files = sources!["examples/styled.rs", "examples/styled.css"]) {
                    DialogStyled()
                }
            }
            Section(title = "API reference") {
                PropsTable(props = ROOT, caption = "Dialog")
                PropsTable(props = TRIGGER, caption = "DialogTrigger")
                PropsTable(props = CONTENT, caption = "DialogContent")
                PropsTable(props = PARTS, caption = "DialogHeader · DialogTitle · DialogDescription")
                PropsTable(props = FOOTER, caption = "DialogFooter")
                PropsTable(props = CLOSE, caption = "DialogClose")
                PropsTable(props = DISMISS, caption = "DialogDismiss")
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
                Callout(kind = CalloutKind::Note, title = "Focus management") {
                    Prose(text = "Opening the dialog moves focus inside and traps **Tab**. Closing it returns focus to the element that had it before.")
                }
                Callout(kind = CalloutKind::Tip, title = "Always write a title") {
                    Prose(text = "`DialogTitle` names the dialog for screen readers and `DialogDescription` describes it. Without a title, it is announced as an unlabelled dialog.")
                }
                Callout(kind = CalloutKind::Warning, title = "Content is rebuilt on every open") {
                    Prose(text = "`DialogContent` takes `ChildrenFn`. Keep state that should survive closing (form values, selections) in signals outside it.")
                }
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

view! {
    Dialog {
        DialogTrigger(variant = ButtonVariant::Outline) {"Open"}
        DialogContent {
            DialogHeader {
                DialogTitle {"Are you absolutely sure?"}
                DialogDescription {"This action cannot be undone."}
            }
            DialogFooter {
                DialogClose(variant = ButtonVariant::Outline) {"Cancel"}
                Button {"Continue"}
            }
        }
    }
}"#;
