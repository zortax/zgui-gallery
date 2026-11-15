//! The Hover Card page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::controlled::HoverCardControlledProps;
use examples::delays::HoverCardDelaysProps;
use examples::demo::HoverCardDemoProps;
use examples::repository::HoverCardRepositoryProps;
use examples::sides::HoverCardSidesProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const ROOT: &[PropDoc] = &[
    prop!(
        "open",
        "Binding<bool>",
        "Unbound",
        "Whether it is shown. A writable signal is kept in sync; with Binding::controlled the caller applies every change."
    ),
    prop!(
        "default_open",
        "bool",
        "false",
        "Whether it starts shown, when uncontrolled."
    ),
    prop!(
        "on_open_change",
        "Option<UnsyncCallback<bool>>",
        "None",
        "Called when the pointer, focus or Escape shows or hides it."
    ),
    prop!(
        "delay",
        "Duration",
        "700 ms",
        "Hover time before the card opens (DEFAULT_DELAY)."
    ),
    prop!(
        "close_delay",
        "Duration",
        "300 ms",
        "Time before it closes once the pointer leaves (DEFAULT_CLOSE_DELAY)."
    ),
    prop!("children", "Children", "—", "The trigger and the content."),
];

const TRIGGER: &[PropDoc] = &[
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the wrapper's own (.zui-hover-card__trigger)."
    ),
    prop!(
        "attrs",
        "Attrs",
        "—",
        "Forwarded attributes. The wrapper is a tab stop and carries aria-expanded."
    ),
    prop!(
        "children",
        "Children",
        "—",
        "Usually a link or a mention."
    ),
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
        "The gap from the trigger, in pixels."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the card's own (.zui-hover-card)."
    ),
    prop!(
        "attrs",
        "Attrs",
        "—",
        "Forwarded to the card."
    ),
    prop!(
        "children",
        "ChildrenFn",
        "—",
        "The preview. Rebuilt every time it appears."
    ),
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["Tab"],
        action: "Focusing the trigger opens the card immediately. Moving focus away closes it.",
    },
    KeyDoc {
        keys: &["Escape"],
        action: "Closes the card while the trigger has focus.",
    },
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Hover Card",
            lead = "For sighted users to preview content available behind a link.",
            trail = vec!["Components", "Overlays"],
            crates = vec!["zgui-ui::hover_card"]
        ) {
            Example(files = sources!["examples/demo.rs", "examples/hover.css"]) { HoverCardDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
                Prose(text = "The card stays open while the pointer is over it. It does not take focus.")
            }
            Section(title = "Examples") {
                Example(title = "Sides", description = "Each side with `placement`. Below and centred by default.", files = sources!["examples/sides.rs", "examples/hover.css"]) {
                    HoverCardSides()
                }
                Example(title = "Delays", description = "Per-card `delay` and `close_delay`.", files = sources!["examples/delays.rs", "examples/hover.css"]) {
                    HoverCardDelays()
                }
                Example(title = "Link preview", description = "A card behind a link inside a sentence, with a custom width.", files = sources!["examples/repository.rs", "examples/repository.css", "examples/hover.css"]) {
                    HoverCardRepository()
                }
                Example(title = "Controlled", description = "Open state in a signal, toggled by a button as well as hover.", files = sources!["examples/controlled.rs", "examples/hover.css"]) {
                    HoverCardControlled()
                }
            }
            Section(title = "API reference") {
                PropsTable(props = ROOT, caption = "HoverCard")
                PropsTable(props = TRIGGER, caption = "HoverCardTrigger")
                PropsTable(props = CONTENT, caption = "HoverCardContent")
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
                Callout(kind = CalloutKind::Warning, title = "Not available on touch") {
                    Prose(text = "Hover cards open on hover and focus, which touch screens lack. Keep the card's content reachable elsewhere, usually through the link itself.")
                }
                Callout(kind = CalloutKind::Note, title = "Closing") {
                    Prose(text = "Clicking outside does not close the card. Leaving the trigger and card, blurring the trigger, or Escape does.")
                }
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

view! {
    HoverCard {
        HoverCardTrigger { text {"@ada"} }
        HoverCardContent {
            row { Avatar(label = "Ada Lovelace") {"AL"} text {"Ada Lovelace"} }
            text {"Joined December 1842"}
        }
    }
}"#;
