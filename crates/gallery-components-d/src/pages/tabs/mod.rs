//! The Tabs page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::controlled::TabsControlledProps;
use examples::demo::TabsDemoProps;
use examples::disabled::TabsDisabledProps;
use examples::icons::TabsWithIconsProps;
use examples::keep_mounted::TabsKeepMountedProps;
use examples::line::TabsLineProps;
use examples::manual::TabsManualProps;
use examples::vertical::TabsVerticalProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const TABS: &[PropDoc] = &[
    prop!(
        "value",
        "Binding<String>",
        "—",
        "Controlled selected tab. A writable signal is updated on change."
    ),
    prop!(
        "default_value",
        "String",
        "\"\"",
        "Initially selected tab, when uncontrolled."
    ),
    prop!(
        "on_change",
        "Option<UnsyncCallback<String>>",
        "None",
        "Called with the selected tab when it changes."
    ),
    prop!(
        "orientation",
        "Orientation",
        "Horizontal",
        "The direction of the tab list and its arrow keys. From zgui_ui_primitives."
    ),
    prop!(
        "activation",
        "TabsActivation",
        "Automatic",
        "Automatic shows a panel when its tab is focused. Manual waits for Enter, Space or a click."
    ),
    prop!(
        "label",
        "Option<String>",
        "None",
        "The accessible name of the tab set."
    ),
    prop!(
        "node_ref",
        "Option<NodeRef>",
        "None",
        "Binds the root element."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the root's own. The root sets data-orientation and data-activation."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes and listeners."),
    prop!(
        "children",
        "Children",
        "—",
        "A TabsList and the TabsContent panels."
    ),
];

const LIST: &[PropDoc] = &[
    prop!(
        "variant",
        "TabsListVariant",
        "Default",
        "Default (a muted background with the active tab raised) or Line (an underline under the active tab)."
    ),
    prop!(
        "label",
        "Option<String>",
        "None",
        "The accessible name of the tab list, if Tabs has none."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the list's own."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
    prop!("children", "Children", "—", "The TabsTriggers."),
];

const TRIGGER: &[PropDoc] = &[
    prop!(
        "value",
        "String",
        "—",
        "The panel this tab shows. Required."
    ),
    prop!(
        "disabled",
        "Signal<bool>",
        "false",
        "Disables the tab. The arrow keys skip it."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the tab's own. The tab sets data-state=\"active\" or \"inactive\"."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes and listeners."),
    prop!("children", "Children", "—", "The label, icons or a badge."),
];

const CONTENT: &[PropDoc] = &[
    prop!(
        "value",
        "String",
        "—",
        "The tab that shows this panel. Required."
    ),
    prop!(
        "keep_mounted",
        "bool",
        "false",
        "Keeps the content mounted while hidden, preserving its state."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the panel's own."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
    prop!(
        "children",
        "ChildrenFn",
        "—",
        "The panel. Rebuilt each time it is shown unless keep_mounted is set."
    ),
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["Tab"],
        action: "Moves focus to the selected tab, then to the panel.",
    },
    KeyDoc {
        keys: &["→", "←"],
        action: "Moves to the next or previous tab in a horizontal strip, wrapping at the ends. Disabled tabs are skipped.",
    },
    KeyDoc {
        keys: &["↓", "↑"],
        action: "Moves to the next or previous tab in a vertical list.",
    },
    KeyDoc {
        keys: &["Home", "End"],
        action: "Moves to the first or last tab.",
    },
    KeyDoc {
        keys: &["Enter", "Space"],
        action: "Shows the focused tab's panel. Needed with TabsActivation::Manual.",
    },
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Tabs",
            lead = "A set of layered sections of content, known as tab panels, that are displayed one at a time.",
            trail = vec!["Components", "Disclosure"],
            crates = vec!["zgui-ui::tabs"]
        ) {
            Example(files = sources!["examples/demo.rs", "examples/demo.css"]) { TabsDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
            }
            Section(title = "Examples") {
                Example(
                    title = "Line",
                    description = "TabsListVariant::Line underlines the active tab.",
                    files = sources!["examples/line.rs", "examples/line.css"]
                ) { TabsLine() }
                Example(
                    title = "With icons",
                    description = "Icons before the label and a badge after it.",
                    files = sources!["examples/icons.rs", "examples/icons.css"]
                ) { TabsWithIcons() }
                Example(
                    title = "Vertical",
                    description = "Orientation::Vertical places the tabs beside the panels.",
                    files = sources!["examples/vertical.rs", "examples/vertical.css"]
                ) { TabsVertical() }
                Example(
                    title = "Manual activation",
                    description = "With TabsActivation::Manual, arrow keys only move focus. Enter, Space or a click shows the panel.",
                    files = sources!["examples/manual.rs", "examples/manual.css"]
                ) { TabsManual() }
                Example(
                    title = "Controlled",
                    description = "An RwSignal<String> as value, stepped by buttons outside the tabs.",
                    files = sources!["examples/controlled.rs", "examples/controlled.css"]
                ) { TabsControlled() }
                Example(
                    title = "Keep mounted",
                    description = "keep_mounted preserves a form's state while another panel is shown.",
                    files = sources!["examples/keep_mounted.rs", "examples/keep_mounted.css"]
                ) { TabsKeepMounted() }
                Example(
                    title = "Disabled",
                    description = "A disabled tab cannot be selected and the arrow keys skip it.",
                    files = sources!["examples/disabled.rs"]
                ) { TabsDisabled() }
            }
            Section(title = "API reference") {
                PropsTable(props = TABS, caption = "Tabs")
                PropsTable(props = LIST, caption = "TabsList")
                PropsTable(props = TRIGGER, caption = "TabsTrigger")
                PropsTable(props = CONTENT, caption = "TabsContent")
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
                Callout(kind = CalloutKind::Note, title = "Accessibility") {
                    Prose(text = "The list is a `TabList` with a single tab stop. Each trigger is a `Tab` that controls its panel, and each panel is a `TabPanel` labelled by its tab. Panels are focusable, so **Tab** reaches a panel even when it has no focusable content.")
                }
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

view! {
    Tabs(default_value = "account", label = "Settings") {
        TabsList {
            TabsTrigger(value = "account") {"Account"}
            TabsTrigger(value = "password") {"Password"}
        }
        TabsContent(value = "account") { text {"Make changes to your account here."} }
        TabsContent(value = "password") { text {"Change your password here."} }
    }
}"#;
