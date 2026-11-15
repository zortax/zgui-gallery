//! The Toggle page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::demo::ToggleDemoProps;
use examples::disabled::ToggleDisabledProps;
use examples::sizes::ToggleSizesProps;
use examples::state::ToggleStateProps;
use examples::toolbar::ToggleToolbarProps;
use examples::variants::ToggleVariantsProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const PROPS: &[PropDoc] = &[
    prop!(
        "pressed",
        "Binding<bool>",
        "Unbound",
        "The pressed state when controlled. Pass an RwSignal, or Binding::controlled(read, write)."
    ),
    prop!(
        "default_pressed",
        "bool",
        "false",
        "The initial state when uncontrolled."
    ),
    prop!(
        "on_change",
        "Option<UnsyncCallback<bool>>",
        "None",
        "Called when the state changes."
    ),
    prop!(
        "variant",
        "ToggleVariant",
        "Default",
        "Default (transparent) or Outline (bordered)."
    ),
    prop!(
        "size",
        "ToggleSize",
        "Md",
        "Sm (30px), Md (34px) or Lg (38px)."
    ),
    prop!(
        "disabled",
        "Signal<bool>",
        "false",
        "Disables the toggle."
    ),
    prop!(
        "label",
        "Option<String>",
        "None",
        "The accessible name, for icon-only toggles."
    ),
    prop!(
        "node_ref",
        "Option<NodeRef>",
        "None",
        "Binds the toggle element."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the toggle's own. Style the on state with [data-state=\"on\"]."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes and listeners."),
    prop!("children", "Children", "—", "An icon, a word, or both."),
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["Space"],
        action: "Turns the focused toggle on or off.",
    },
    KeyDoc {
        keys: &["Enter"],
        action: "Turns the focused toggle on or off.",
    },
    KeyDoc {
        keys: &["Tab"],
        action: "Moves focus to the next control.",
    },
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Toggle",
            lead = "A two-state button that can be either on or off.",
            trail = vec!["Components", "Actions"],
            crates = vec!["zgui-ui::toggle"]
        ) {
            Example(files = sources!["examples/demo.rs"]) { ToggleDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
                Prose(text = "Use a toggle in toolbars. For a setting in a list, use a Switch.")
                row(class = "doc-row") {
                    PageLink(to = "switch") {"Switch"}
                    PageLink(to = "toggle-group") {"Toggle Group"}
                }
            }
            Section(title = "Examples") {
                Example(title = "Variants", description = "Default and Outline.", files = sources!["examples/variants.rs"]) {
                    ToggleVariants()
                }
                Example(title = "Sizes", description = "Sm, Md and Lg.", files = sources!["examples/sizes.rs"]) {
                    ToggleSizes()
                }
                Example(title = "Disabled", description = "Disabled toggles, on and off.", files = sources!["examples/disabled.rs"]) {
                    ToggleDisabled()
                }
                Example(title = "Who owns the state", description = "Uncontrolled, bound to an RwSignal, and controlled with Binding::controlled.", files = sources!["examples/state.rs", "examples/state.css"]) {
                    ToggleState()
                }
                Example(title = "Editor toolbar", description = "Icon toggles with labels and tooltips.", files = sources!["examples/toolbar.rs", "examples/toolbar.css"]) {
                    ToggleToolbar()
                }
            }
            Section(title = "API reference") {
                PropsTable(props = PROPS, caption = "Toggle")
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
            }
            Section(title = "Accessibility") {
                Prose(text = "A toggle is announced as a button with a pressed state. Give icon-only toggles a `label`, and keep it the same in both states (\"Bold\", not \"Make bold\" and \"Remove bold\").")
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

let bold = RwSignal::new_local(false);

view! {
    Toggle(pressed = bold, label = "Bold") { Lucide(icon = lucide::BOLD) }
}"#;
