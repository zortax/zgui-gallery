//! The Collapsible page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::controlled::CollapsibleControlledProps;
use examples::demo::CollapsibleDemoProps;
use examples::disabled::CollapsibleDisabledProps;
use examples::file_tree::CollapsibleFileTreeProps;
use examples::settings::CollapsibleSettingsProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const COLLAPSIBLE: &[PropDoc] = &[
    prop!(
        "open",
        "Binding<bool>",
        "—",
        "Controlled open state. A writable signal is updated on change."
    ),
    prop!(
        "default_open",
        "bool",
        "false",
        "Initial open state, when uncontrolled."
    ),
    prop!(
        "on_open_change",
        "Option<UnsyncCallback<bool>>",
        "None",
        "Called when it opens or closes."
    ),
    prop!(
        "disabled",
        "Signal<bool>",
        "false",
        "Stops the trigger from opening or closing it."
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
        "Classes merged after the root's own. The root sets data-state=\"open\" or \"closed\"."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes and listeners."),
    prop!(
        "children",
        "Children",
        "—",
        "A CollapsibleTrigger, a CollapsibleContent and any other content."
    ),
];

const TRIGGER: &[PropDoc] = &[
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the trigger's own. Also sets data-state."
    ),
    prop!(
        "attrs",
        "Attrs",
        "—",
        "Forwarded attributes and listeners, for example a11y:label for an icon-only trigger."
    ),
    prop!("children", "Children", "—", "The trigger's content."),
];

const CONTENT: &[PropDoc] = &[
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the content's own."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
    prop!(
        "children",
        "Children",
        "—",
        "The collapsible content. Stays mounted while closed."
    ),
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["Enter", "Space"],
        action: "Opens or closes the content from the focused trigger.",
    },
    KeyDoc {
        keys: &["Tab"],
        action: "Moves focus to the next control, into the content when it is open.",
    },
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Collapsible",
            lead = "An interactive component which expands and collapses a panel.",
            trail = vec!["Components", "Disclosure"],
            crates = vec!["zgui-ui::collapsible"]
        ) {
            Example(files = sources!["examples/demo.rs", "examples/demo.css"]) { CollapsibleDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
            }
            Section(title = "Examples") {
                Example(
                    title = "File tree",
                    description = "Nested collapsibles as a folder tree.",
                    files = sources!["examples/file_tree.rs", "examples/file_tree.css"]
                ) { CollapsibleFileTree() }
                Example(
                    title = "Controlled",
                    description = "An RwSignal<bool> as open, read and set from outside.",
                    files = sources!["examples/controlled.rs", "examples/controlled.css"]
                ) { CollapsibleControlled() }
                Example(
                    title = "Advanced options",
                    description = "Optional form fields folded away inside a card.",
                    files = sources!["examples/settings.rs", "examples/settings.css"]
                ) { CollapsibleSettings() }
                Example(
                    title = "Disabled",
                    description = "A disabled collapsible cannot be opened.",
                    files = sources!["examples/disabled.rs", "examples/disabled.css"]
                ) { CollapsibleDisabled() }
            }
            Section(title = "API reference") {
                PropsTable(props = COLLAPSIBLE, caption = "Collapsible")
                PropsTable(props = TRIGGER, caption = "CollapsibleTrigger")
                PropsTable(props = CONTENT, caption = "CollapsibleContent")
                Prose(text = "The content's measured height is exposed as `--zui-collapsible-height` and animated with `--zui-motion-duration-slow`. Override the transition on `.zui-collapsible__content` to change it.")
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
                Callout(kind = CalloutKind::Note, title = "Accessibility") {
                    Prose(text = "The trigger is a button with `expanded` and a `controls` relation to the content. Closed content is hidden from assistive technology. Give an icon-only trigger an `a11y:label`.")
                }
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

view! {
    Collapsible {
        CollapsibleTrigger {"Can I use this in my project?"}
        CollapsibleContent {
            text {"Yes. Free to use for personal and commercial projects."}
        }
    }
}"#;
