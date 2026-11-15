//! The Switch page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::controlled::SwitchControlledProps;
use examples::demo::SwitchDemoProps;
use examples::field::SwitchFieldProps;
use examples::settings::SwitchSettingsProps;
use examples::signal::SwitchSignalProps;
use examples::sizes::SwitchSizesProps;
use examples::states::SwitchStatesProps;
use examples::uncontrolled::SwitchUncontrolledProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const PROPS: &[PropDoc] = &[
    prop!(
        "checked",
        "Binding<bool>",
        "Unbound",
        "Whether the switch is on, when controlled. An RwSignal<bool> binds both ways; Binding::controlled(read, write) can accept or reject each change."
    ),
    prop!(
        "default_checked",
        "bool",
        "false",
        "The initial state when uncontrolled."
    ),
    prop!(
        "on_change",
        "Option<UnsyncCallback<bool>>",
        "None",
        "Called with the new state after each toggle."
    ),
    prop!(
        "disabled",
        "Signal<bool>",
        "false",
        "Disables the switch."
    ),
    prop!(
        "size",
        "SwitchSize",
        "Md",
        "Md or Sm."
    ),
    prop!(
        "labelled_by",
        "Option<NodeRef>",
        "None",
        "The element whose text names the switch, usually a Label."
    ),
    prop!(
        "node_ref",
        "Option<NodeRef>",
        "None",
        "Binds the switch, for a Label's control."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the switch's own (zui-switch)."
    ),
    prop!(
        "attrs",
        "Attrs",
        "—",
        "Forwarded attributes and listeners. Use a11y:label when there is no visible label."
    ),
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["Space"],
        action: "Toggles the focused switch.",
    },
    KeyDoc {
        keys: &["Enter"],
        action: "Toggles the focused switch.",
    },
    KeyDoc {
        keys: &["Tab"],
        action: "Moves to the next control.",
    },
];

#[component]
fn Page() -> impl IntoView {
    crate::pages::preview::install();
    view! {
        DocPage(
            title = "Switch",
            lead = "A control that toggles between on and off.",
            trail = vec!["Components", "Forms"],
            crates = vec!["zgui-ui::switch"]
        ) {
            Example(files = sources!["examples/demo.rs", "examples/demo.css"]) { SwitchDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
            }
            Section(title = "Examples") {
                Example(title = "Sizes", description = "`SwitchSize::Sm` and the default `Md`.", files = sources!["examples/sizes.rs", "examples/cells.css"]) {
                    SwitchSizes()
                }
                Example(title = "States", description = "Off, on and disabled.", files = sources!["examples/states.rs", "examples/cells.css"]) {
                    SwitchStates()
                }
                Example(title = "Uncontrolled", description = "Starts from `default_checked`. `on_change` reports each toggle.", files = sources!["examples/uncontrolled.rs", "examples/state.css"]) {
                    SwitchUncontrolled()
                }
                Example(title = "Shared signal", description = "A labelled switch and a button share an `RwSignal`.", files = sources!["examples/signal.rs", "examples/signal.css"]) {
                    SwitchSignal()
                }
                Example(title = "Controlled", description = "`Binding::controlled` keeps the switch off until a connection succeeds.", files = sources!["examples/controlled.rs", "examples/state.css"]) {
                    SwitchControlled()
                }
                Example(title = "Settings list", description = "Notification settings. Turning push off disables the switches that depend on it.", files = sources!["examples/settings.rs", "examples/settings.css"]) {
                    SwitchSettings()
                }
                Example(title = "In a field", description = "A horizontal `Field` with a title and description.", files = sources!["examples/field.rs", "examples/field.css"]) {
                    SwitchField()
                }
            }
            Section(title = "API reference") {
                PropsTable(props = PROPS, caption = "Switch")
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
                Callout(kind = CalloutKind::Note, title = "Accessibility") {
                    Prose(text = "Announced as a switch. Name it with a `Label` and `labelled_by`, or with `a11y:label`.")
                }
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

let wifi = RwSignal::new_local(true);

view! {
    Switch(checked = wifi, a11y:label = "Wi-Fi")
}"#;
