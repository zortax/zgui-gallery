//! The Alert Dialog page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::demo::AlertDialogDemoProps;
use examples::from_menu::AlertDialogFromMenuProps;
use examples::media::AlertDialogWithMediaProps;
use examples::pending::AlertDialogPendingProps;
use examples::sizes::AlertDialogSizesProps;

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
        "Called when the alert dialog opens or closes on its own."
    ),
    prop!("children", "Children", "—", "The trigger and the content."),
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
    prop!("attrs", "Attrs", "—", "Forwarded attributes and listeners."),
    prop!("children", "Children", "—", "The label."),
];

const CONTENT: &[PropDoc] = &[
    prop!(
        "size",
        "AlertDialogSize",
        "Default",
        "Default: wide, buttons on the right. Sm: narrow and centred, buttons share the width."
    ),
    prop!(
        "dismiss_on_escape",
        "Signal<bool>",
        "true",
        "Whether Escape closes it. A press outside never does."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the surface's own (.zui-dialog.zui-alert-dialog)."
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
        "The dialog content. Rebuilt on every open."
    ),
];

const MEDIA: &[PropDoc] = &[
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after its own (.zui-alert-dialog__media)."
    ),
    prop!(
        "children",
        "Children",
        "—",
        "An icon, drawn at 32 px in a tinted square. Hidden from assistive technology."
    ),
];

const ACTION: &[PropDoc] = &[
    prop!(
        "variant",
        "ButtonVariant",
        "Default",
        "The button style. Use Destructive for an irreversible action."
    ),
    prop!("size", "ButtonSize", "Md", "The button size."),
    prop!(
        "node_ref",
        "Option<NodeRef>",
        "None",
        "Binds the button element."
    ),
    prop!(
        "on:click",
        "listener",
        "—",
        "Runs before the dialog closes."
    ),
    prop!("children", "Children", "—", "The label."),
];

const CANCEL: &[PropDoc] = &[
    prop!("variant", "ButtonVariant", "Outline", "The button style."),
    prop!("size", "ButtonSize", "Md", "The button size."),
    prop!(
        "on:click",
        "listener",
        "—",
        "Runs before the dialog closes."
    ),
    prop!("children", "Children", "—", "The label."),
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["Enter"],
        action: "On the trigger, opens the dialog. On a button, presses it.",
    },
    KeyDoc {
        keys: &["Space"],
        action: "On the trigger, opens the dialog. On a button, presses it.",
    },
    KeyDoc {
        keys: &["Tab"],
        action: "Moves between buttons. Focus stays inside the dialog.",
    },
    KeyDoc {
        keys: &["Shift+Tab"],
        action: "Moves back between buttons.",
    },
    KeyDoc {
        keys: &["Escape"],
        action: "Closes the dialog like Cancel, unless dismiss_on_escape is false.",
    },
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Alert Dialog",
            lead = "A modal dialog that interrupts the user with important content and expects a response.",
            trail = vec!["Components", "Overlays"],
            crates = vec!["zgui-ui::alert_dialog"]
        ) {
            Example(files = sources!["examples/demo.rs"]) { AlertDialogDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
                Prose(text = "A `Dialog` that requires an answer. Clicking outside does not close it, and there is no close button in the corner.")
            }
            Section(title = "Examples") {
                Example(title = "Sizes", description = "The Default and Sm sizes.", files = sources!["examples/sizes.rs"]) {
                    AlertDialogSizes()
                }
                Example(title = "With media", description = "An icon above the title with `AlertDialogMedia`.", files = sources!["examples/media.rs"]) {
                    AlertDialogWithMedia()
                }
                Example(title = "Pending action", description = "A plain `Button` instead of `AlertDialogAction` keeps the dialog open while the action runs.", files = sources!["examples/pending.rs"]) {
                    AlertDialogPending()
                }
                Example(title = "Opened from a menu", description = "A controlled alert dialog opened from a menu item.", files = sources!["examples/from_menu.rs"]) {
                    AlertDialogFromMenu()
                }
            }
            Section(title = "API reference") {
                PropsTable(props = ROOT, caption = "AlertDialog")
                PropsTable(props = TRIGGER, caption = "AlertDialogTrigger")
                PropsTable(props = CONTENT, caption = "AlertDialogContent")
                PropsTable(props = MEDIA, caption = "AlertDialogMedia")
                PropsTable(props = ACTION, caption = "AlertDialogAction")
                PropsTable(props = CANCEL, caption = "AlertDialogCancel")
                Prose(text = "`AlertDialogHeader`, `AlertDialogTitle`, `AlertDialogDescription` and `AlertDialogFooter` are re-exports of the dialog parts and take the same props.")
                row(class = "doc-row") { PageLink(to = "dialog") {"Dialog API reference"} }
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
                Callout(kind = CalloutKind::Warning, title = "Keep Escape") {
                    Prose(text = "With `dismiss_on_escape = false`, keyboard users can only leave through the buttons. Turn Escape off only while an action is running, as in the pending example.")
                }
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

view! {
    AlertDialog {
        AlertDialogTrigger(variant = ButtonVariant::Destructive) {"Delete"}
        AlertDialogContent {
            AlertDialogHeader {
                AlertDialogTitle {"Delete this project?"}
                AlertDialogDescription {"Its history goes with it."}
            }
            AlertDialogFooter {
                AlertDialogCancel {"Keep it"}
                AlertDialogAction(variant = ButtonVariant::Destructive) {"Delete"}
            }
        }
    }
}"#;
