//! The Tooltip page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::arrow::TooltipWithArrowProps;
use examples::controlled::TooltipControlledProps;
use examples::delays::TooltipSharedDelayProps;
use examples::demo::TooltipDemoProps;
use examples::disabled::TooltipDisabledProps;
use examples::sides::TooltipSidesProps;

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
        "Option<Duration>",
        "provider, else 0 ms",
        "Hover time before it opens. Overrides the provider."
    ),
    prop!(
        "close_delay",
        "Option<Duration>",
        "provider, else 150 ms",
        "Time before it closes once the pointer leaves. Overrides the provider."
    ),
    prop!("children", "Children", "—", "The trigger and the content."),
];

const PROVIDER: &[PropDoc] = &[
    prop!(
        "delay",
        "Duration",
        "0 ms",
        "Default open delay for tooltips inside."
    ),
    prop!(
        "close_delay",
        "Duration",
        "150 ms",
        "Default close delay for tooltips inside."
    ),
    prop!(
        "children",
        "Children",
        "—",
        "The region. One tooltip shows at a time; moving to the next opens it immediately."
    ),
];

const TRIGGER: &[PropDoc] = &[
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the wrapper's own (.zui-tooltip__trigger)."
    ),
    prop!(
        "attrs",
        "Attrs",
        "—",
        "Forwarded attributes. The wrapper carries data-state and is described by the tooltip."
    ),
    prop!(
        "children",
        "Children",
        "—",
        "The control. The wrapper adds no tab stop."
    ),
];

const CONTENT: &[PropDoc] = &[
    prop!(
        "placement",
        "Signal<Placement>",
        "Placement::TOP",
        "Preferred position: Placement::new(Side, Align). Flips to stay in the window."
    ),
    prop!(
        "offset",
        "f32",
        "DEFAULT_OFFSET",
        "The gap from the trigger. With an arrow it is never less than ARROW_REACH."
    ),
    prop!(
        "arrow",
        "bool",
        "true",
        "Whether to draw an arrow pointing at the trigger."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the label's own (.zui-tooltip)."
    ),
    prop!(
        "attrs",
        "Attrs",
        "—",
        "Forwarded to the label."
    ),
    prop!(
        "children",
        "ChildrenFn",
        "—",
        "The tooltip text. Rebuilt on every show; cannot hold focusable content."
    ),
];

const ARROW: &[PropDoc] = &[prop!(
    "class / attrs",
    "Classes / Attrs",
    "—",
    "The arrow, for placing it yourself when arrow = false. Decorative."
)];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["Tab"],
        action: "Focusing the trigger shows the tooltip immediately. Moving focus away hides it.",
    },
    KeyDoc {
        keys: &["Escape"],
        action: "Hides the tooltip without moving focus. If none is showing, Escape reaches the enclosing dialog or menu.",
    },
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Tooltip",
            lead = "A popup that displays information related to an element when it receives keyboard focus or the mouse hovers over it.",
            trail = vec!["Components", "Overlays"],
            crates = vec!["zgui-ui::tooltip"]
        ) {
            Example(files = sources!["examples/demo.rs", "examples/demo.css"]) { TooltipDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
                Prose(text = "`TooltipTrigger` wraps the control. The tooltip text is also the trigger's accessible description, so screen readers announce it even while the tooltip is hidden.")
            }
            Section(title = "Examples") {
                Example(title = "Sides", description = "Each side with `placement`. Above and centred by default.", files = sources!["examples/sides.rs"]) {
                    TooltipSides()
                }
                Example(title = "Shared delay", description = "TooltipProvider sets one delay for a region; a tooltip's own delay overrides it.", files = sources!["examples/delays.rs"]) {
                    TooltipSharedDelay()
                }
                Example(title = "Arrow and offset", description = "The arrow is on by default and points at the trigger on any side.", files = sources!["examples/arrow.rs"]) {
                    TooltipWithArrow()
                }
                Example(title = "Controlled", description = "Open state in a signal. The pointer and focus can still close it.", files = sources!["examples/controlled.rs"]) {
                    TooltipControlled()
                }
                Example(title = "Disabled control", description = "A tooltip on a disabled button.", files = sources!["examples/disabled.rs"]) {
                    TooltipDisabled()
                }
            }
            Section(title = "API reference") {
                PropsTable(props = ROOT, caption = "Tooltip")
                PropsTable(props = PROVIDER, caption = "TooltipProvider")
                PropsTable(props = TRIGGER, caption = "TooltipTrigger")
                PropsTable(props = CONTENT, caption = "TooltipContent")
                PropsTable(props = ARROW, caption = "TooltipArrow")
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
                Callout(kind = CalloutKind::Warning, title = "No interactive content") {
                    Prose(text = "Tooltips disappear when the pointer leaves, so they must not contain links or buttons or be the only place for information. Use a `Popover` for controls and a `HoverCard` for previews.")
                }
                Callout(kind = CalloutKind::Tip, title = "One provider per window") {
                    Prose(text = "Applications usually wrap the window in one `TooltipProvider` and add inner providers only where a different delay is needed.")
                }
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

view! {
    Tooltip {
        TooltipTrigger {
            Button(size = ButtonSize::Icon, a11y:label = "Bold") {"B"}
        }
        TooltipContent {"Bold"}
    }
}"#;
