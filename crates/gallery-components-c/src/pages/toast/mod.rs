//! The Toast page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::actions::ToastActionsProps;
use examples::corner::ToastCornersProps;
use examples::demo::ToastDemoProps;
use examples::kinds::ToastKindsProps;
use examples::lifetime::ToastLifetimeProps;
use examples::promise::ToastPromiseProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const TOASTER: &[PropDoc] = &[
    prop!(
        "corner",
        "ToastCorner",
        "BottomRight",
        "The corner the stack grows from: TopLeft, TopRight, BottomLeft or BottomRight."
    ),
    prop!(
        "limit",
        "usize",
        "3",
        "Maximum number of visible toasts. The oldest leave when more arrive."
    ),
    prop!(
        "label",
        "String",
        "\"Notifications\"",
        "The name of the status region, for assistive technology."
    ),
    prop!(
        "dismiss_label",
        "String",
        "\"Dismiss\"",
        "The accessible name of each toast's close button."
    ),
    prop!(
        "class / attrs",
        "Classes / Attrs",
        "—",
        "Merged onto the portalled region (.zui-toast__region)."
    ),
    prop!(
        "children",
        "Children",
        "—",
        "The application. Anything inside can reach the queue with use_toaster()."
    ),
];

const TOAST: &[PropDoc] = &[
    prop!(
        "Toast::new",
        "impl Into<String>",
        "—",
        "A toast with a title, the Normal kind and the default 4 s duration."
    ),
    prop!(
        ".description",
        "impl Into<String>",
        "None",
        "The line under the title."
    ),
    prop!(
        ".kind",
        "ToastKind",
        "Normal",
        "Normal, Success, Info, Warning, Error or Loading. Picks the icon; Error is announced assertively."
    ),
    prop!(
        ".duration",
        "Duration",
        "4 s",
        "How long it stays. Paused while the pointer is over the stack."
    ),
    prop!(
        ".persistent",
        "—",
        "—",
        "Stays until dismissed."
    ),
    prop!(
        ".action",
        "label, impl Fn()",
        "None",
        "An action button, such as Undo. Pressing it dismisses the toast."
    ),
    prop!(
        ".destructive_action",
        "label, impl Fn()",
        "None",
        "An action button in the destructive tone (data-tone=\"destructive\")."
    ),
    prop!(
        ".cancel",
        "label, impl Fn()",
        "None",
        "A secondary button that dismisses the toast."
    ),
];

const QUEUE: &[PropDoc] = &[
    prop!(
        "use_toaster()",
        "Option<ToastQueue>",
        "—",
        "The nearest Toaster's queue, or None outside one. Copy, so capture it in handlers."
    ),
    prop!(
        "push",
        "Toast -> ToastId",
        "—",
        "Adds a toast at the top of the stack and returns its id."
    ),
    prop!(
        "replace",
        "ToastId, Toast -> bool",
        "—",
        "Replaces a visible toast's content and restarts its timer. Useful for loading → done."
    ),
    prop!(
        "dismiss",
        "ToastId",
        "—",
        "Dismisses one toast."
    ),
    prop!("clear", "—", "—", "Dismisses all toasts."),
    prop!(
        "toast_of",
        "ToastId -> Option<Toast>",
        "—",
        "The current content of a visible toast."
    ),
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["Tab"],
        action: "Moves through each toast's buttons.",
    },
    KeyDoc {
        keys: &["Enter"],
        action: "Presses the focused toast button.",
    },
    KeyDoc {
        keys: &["Space"],
        action: "Presses the focused toast button.",
    },
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Toast",
            lead = "A succinct message that is displayed temporarily.",
            trail = vec!["Components", "Feedback"],
            crates = vec!["zgui-ui::toast"]
        ) {
            Example(files = sources!["examples/demo.rs"]) { ToastDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
                Prose(text = "Wrap the application in a `Toaster`, then call `use_toaster()` anywhere inside and push a `Toast`. Toasts render above open dialogs.")
            }
            Section(title = "Examples") {
                Example(title = "Kinds", description = "Each `ToastKind`. All but Normal show an icon.", files = sources!["examples/kinds.rs"]) {
                    ToastKinds()
                }
                Example(title = "Actions", description = "An Undo action, a destructive action with cancel, and a persistent toast.", files = sources!["examples/actions.rs"]) {
                    ToastActions()
                }
                Example(title = "Loading, then done", description = "Push a Loading toast, keep its id, then replace it with the result.", files = sources!["examples/promise.rs"]) {
                    ToastPromise()
                }
                Example(title = "Duration and dismissal", description = "Custom durations, dismissing by id, and `clear`.", files = sources!["examples/lifetime.rs"]) {
                    ToastLifetime()
                }
                Example(title = "Corners", description = "`corner` is set on the Toaster. Each button pushes to its own toaster.", files = sources!["examples/corner.rs"]) {
                    ToastCorners()
                }
            }
            Section(title = "API reference") {
                PropsTable(props = TOASTER, caption = "Toaster")
                PropsTable(props = TOAST, caption = "Toast (builder)")
                PropsTable(props = QUEUE, caption = "ToastQueue")
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
                Callout(kind = CalloutKind::Note, title = "Announcements") {
                    Prose(text = "Toasts are announced politely when they arrive, except `Error`, which is announced assertively. Toasts never take focus.")
                }
                Callout(kind = CalloutKind::Tip, title = "Reading time") {
                    Prose(text = "Timers pause while the pointer is over the stack. Make a toast with a required action `persistent`, so keyboard users can reach it before it disappears.")
                }
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

// Once, around the application.
view! { Toaster(corner = ToastCorner::BottomRight) { App() } }

// Anywhere inside it.
let toasts = use_toaster();
view! {
    Button(on:click = move |_| {
        if let Some(toasts) = toasts {
            toasts.push(Toast::new("Saved").kind(ToastKind::Success));
        }
    }) {"Save"}
}"#;
