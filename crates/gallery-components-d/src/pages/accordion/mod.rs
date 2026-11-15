//! The Accordion page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::always_open::AccordionAlwaysOpenProps;
use examples::controlled::AccordionControlledProps;
use examples::demo::AccordionDemoProps;
use examples::disabled::AccordionDisabledProps;
use examples::faq::AccordionFaqProps;
use examples::multiple::AccordionMultipleProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const ACCORDION: &[PropDoc] = &[
    prop!(
        "value",
        "Binding<Vec<String>>",
        "—",
        "Controlled open sections. A writable signal is updated on change."
    ),
    prop!(
        "default_value",
        "Option<Vec<String>>",
        "None",
        "Initially open sections, when uncontrolled."
    ),
    prop!(
        "on_change",
        "Option<UnsyncCallback<Vec<String>>>",
        "None",
        "Called with the open sections when they change."
    ),
    prop!(
        "selection",
        "AccordionSelection",
        "Single",
        "Single: opening one section closes the others. Multiple: any number may be open."
    ),
    prop!(
        "collapsible",
        "bool",
        "true",
        "Whether a Single accordion may close its last open section."
    ),
    prop!(
        "disabled",
        "Signal<bool>",
        "false",
        "Disables every section."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the accordion's own."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes and listeners."),
    prop!("children", "Children", "—", "The AccordionItems."),
];

const ITEM: &[PropDoc] = &[
    prop!(
        "value",
        "String",
        "—",
        "Identifies the section in value. Required."
    ),
    prop!(
        "disabled",
        "Signal<bool>",
        "false",
        "Disables this section only."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the item's own."
    ),
    prop!(
        "attrs",
        "Attrs",
        "—",
        "Forwarded attributes. The item sets data-state=\"open\" or \"closed\"."
    ),
    prop!(
        "children",
        "Children",
        "—",
        "One AccordionTrigger and one AccordionContent."
    ),
];

const TRIGGER: &[PropDoc] = &[
    prop!(
        "level",
        "usize",
        "3",
        "The heading level announced to assistive technology."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the trigger's own."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes and listeners."),
    prop!(
        "children",
        "Children",
        "—",
        "The heading. A chevron is drawn after it."
    ),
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
        "The section body. Its height animates via --zui-collapsible-height."
    ),
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["Tab"],
        action: "Moves focus to the last focused heading, then out. The accordion is a single tab stop.",
    },
    KeyDoc {
        keys: &["↓"],
        action: "Moves focus to the next heading.",
    },
    KeyDoc {
        keys: &["↑"],
        action: "Moves focus to the previous heading.",
    },
    KeyDoc {
        keys: &["Home"],
        action: "Moves focus to the first heading.",
    },
    KeyDoc {
        keys: &["End"],
        action: "Moves focus to the last heading.",
    },
    KeyDoc {
        keys: &["Enter", "Space"],
        action: "Opens or closes the focused section.",
    },
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Accordion",
            lead = "A vertically stacked set of interactive headings that each reveal a section of content.",
            trail = vec!["Components", "Disclosure"],
            crates = vec!["zgui-ui::accordion"]
        ) {
            Example(files = sources!["examples/demo.rs", "examples/demo.css"]) { AccordionDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
            }
            Section(title = "Examples") {
                Example(
                    title = "Multiple",
                    description = "AccordionSelection::Multiple lets any number of sections stay open.",
                    files = sources!["examples/multiple.rs", "examples/multiple.css"]
                ) { AccordionMultiple() }
                Example(
                    title = "Always one open",
                    description = "collapsible = false prevents closing the last open section.",
                    files = sources!["examples/always_open.rs", "examples/always_open.css"]
                ) { AccordionAlwaysOpen() }
                Example(
                    title = "Controlled",
                    description = "Open and close sections from outside with an RwSignal<Vec<String>> as value.",
                    files = sources!["examples/controlled.rs", "examples/controlled.css"]
                ) { AccordionControlled() }
                Example(
                    title = "Disabled",
                    description = "Disable one item, or the whole accordion through a signal.",
                    files = sources!["examples/disabled.rs", "examples/disabled.css"]
                ) { AccordionDisabled() }
                Example(
                    title = "FAQ",
                    description = "Card-style items with icons and actions, styled with a class.",
                    files = sources!["examples/faq.rs", "examples/faq.css"]
                ) { AccordionFaq() }
            }
            Section(title = "API reference") {
                PropsTable(props = ACCORDION, caption = "Accordion")
                PropsTable(props = ITEM, caption = "AccordionItem")
                PropsTable(props = TRIGGER, caption = "AccordionTrigger")
                PropsTable(props = CONTENT, caption = "AccordionContent")
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
                Callout(kind = CalloutKind::Note, title = "Accessibility") {
                    Prose(text = "Each trigger is a button inside a heading of `level`, with `expanded` and `controls` set. The content is a region labelled by its heading and is hidden from assistive technology while closed. Arrow keys move focus without opening sections.")
                }
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

view! {
    Accordion(default_value = vec!["item-1".to_owned()]) {
        AccordionItem(value = "item-1") {
            AccordionTrigger {"Is it accessible?"}
            AccordionContent {
                text {"Yes. It follows the WAI-ARIA accordion pattern."}
            }
        }
    }
}"#;
