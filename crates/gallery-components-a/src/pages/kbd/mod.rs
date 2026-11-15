//! The Kbd page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::button::KbdInButtonProps;
use examples::demo::KbdDemoProps;
use examples::group::KbdGroupsProps;
use examples::input::KbdInInputProps;
use examples::shortcuts::KbdShortcutsProps;
use examples::tooltip::KbdInTooltipProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const KBD: &[PropDoc] = &[
    prop!("class", "Classes", "—", "Classes merged after its own."),
    prop!(
        "attrs",
        "Attrs",
        "—",
        "Forwarded attributes, for example a11y:label."
    ),
    prop!(
        "children",
        "Children",
        "—",
        "The key name, a symbol such as ⌘, or an icon."
    ),
];

const GROUP: &[PropDoc] = &[
    prop!("class", "Classes", "—", "Classes merged after its own."),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
    prop!(
        "children",
        "Children",
        "—",
        "Kbd keys and any text between them, such as \"+\"."
    ),
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Kbd",
            lead = "Used to display textual user input from keyboard.",
            trail = vec!["Components", "Display"],
            crates = vec!["zgui-ui::kbd"]
        ) {
            Example(files = sources!["examples/demo.rs", "examples/kbd.css"]) { KbdDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
                Prose(text = "Kbd ignores pointer events, so clicks pass through to the element behind it.")
            }
            Section(title = "Examples") {
                Example(title = "Groups", description = "Key combinations and sequences with KbdGroup.", files = sources!["examples/group.rs", "examples/kbd.css"]) {
                    KbdGroups()
                }
                Example(title = "In buttons", description = "Shortcuts inside buttons.", files = sources!["examples/button.rs", "examples/button.css"]) {
                    KbdInButton()
                }
                Example(title = "In a tooltip", description = "Hover the buttons.", files = sources!["examples/tooltip.rs", "examples/kbd.css"], min_height = "200px") {
                    KbdInTooltip()
                }
                Example(title = "In an input", description = "A search field with its shortcut.", files = sources!["examples/input.rs", "examples/input.css"]) {
                    KbdInInput()
                }
                Example(title = "Shortcut sheet", description = "A shortcut reference that switches by platform.", files = sources!["examples/shortcuts.rs", "examples/shortcuts.css"]) {
                    KbdShortcuts()
                }
            }
            Section(title = "API reference") {
                PropsTable(props = KBD, caption = "Kbd")
                PropsTable(props = GROUP, caption = "KbdGroup")
            }
            Section(title = "Accessibility") {
                Prose(text = "Kbd is read as its text. Screen readers handle symbols such as ⌘ inconsistently, so give icon keys a `label`.")
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

view! {
    KbdGroup {
        Kbd {"Ctrl"}
        Kbd {"K"}
    }
}"#;
