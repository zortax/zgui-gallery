//! The Button Group page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::demo::ButtonGroupDemoProps;
use examples::input::ButtonGroupWithInputProps;
use examples::orientation::ButtonGroupOrientationsProps;
use examples::sizes::ButtonGroupSizesProps;
use examples::split::ButtonGroupSplitProps;
use examples::stepper::ButtonGroupStepperProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const GROUP: &[PropDoc] = &[
    prop!(
        "orientation",
        "ButtonGroupOrientation",
        "Horizontal",
        "Horizontal or Vertical."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the group's own."
    ),
    prop!(
        "attrs",
        "Attrs",
        "—",
        "Forwarded attributes, usually a11y:label."
    ),
    prop!(
        "children",
        "Children",
        "—",
        "Buttons, inputs, menu triggers, ButtonGroupText and ButtonGroupSeparator. A nested ButtonGroup is spaced apart."
    ),
];

const TEXT: &[PropDoc] = &[
    prop!("class", "Classes", "—", "Classes merged after its own."),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
    prop!(
        "children",
        "Children",
        "—",
        "A prefix, unit or count."
    ),
];

const SEPARATOR: &[PropDoc] = &[
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after its own. Set the colour with background-color."
    ),
    prop!(
        "attrs",
        "Attrs",
        "—",
        "Forwarded attributes."
    ),
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["Tab"],
        action: "Moves to the next control. Each member is its own tab stop.",
    },
    KeyDoc {
        keys: &["Shift+Tab"],
        action: "Moves to the previous control.",
    },
    KeyDoc {
        keys: &["Enter"],
        action: "Presses the focused button.",
    },
    KeyDoc {
        keys: &["Space"],
        action: "Presses the focused button.",
    },
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Button Group",
            lead = "A container that groups related buttons together with consistent styling.",
            trail = vec!["Components", "Actions"],
            crates = vec!["zgui-ui::button_group"]
        ) {
            Example(files = sources!["examples/demo.rs"], min_height = "220px") { ButtonGroupDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
                Callout(kind = CalloutKind::Tip, title = "Choosing between options?") {
                    Prose(text = "For options that can be on or off, such as text alignment, use a Toggle Group.")
                    row(class = "doc-row") { PageLink(to = "toggle-group") {"Toggle Group"} }
                }
            }
            Section(title = "Examples") {
                Example(title = "Orientation", description = "Horizontal and vertical groups.", files = sources!["examples/orientation.rs"]) {
                    ButtonGroupOrientations()
                }
                Example(title = "Sizes", description = "Groups take the size of their buttons.", files = sources!["examples/sizes.rs"]) {
                    ButtonGroupSizes()
                }
                Example(title = "Split button and counts", description = "A split button with a menu, and ButtonGroupText for counts.", files = sources!["examples/split.rs", "examples/split.css"], min_height = "220px") {
                    ButtonGroupSplit()
                }
                Example(title = "With an input", description = "A prefix, an input and a button.", files = sources!["examples/input.rs", "examples/input.css"]) {
                    ButtonGroupWithInput()
                }
                Example(title = "Stepper", description = "Minus and plus buttons around a count.", files = sources!["examples/stepper.rs", "examples/stepper.css"]) {
                    ButtonGroupStepper()
                }
            }
            Section(title = "API reference") {
                PropsTable(props = GROUP, caption = "ButtonGroup")
                PropsTable(props = TEXT, caption = "ButtonGroupText")
                PropsTable(props = SEPARATOR, caption = "ButtonGroupSeparator")
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
            }
            Section(title = "Accessibility") {
                Prose(text = "The group is announced as a group. Name it with `a11y:label` when the buttons don't make the context clear, and label every icon-only button.")
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

view! {
    ButtonGroup(a11y:label = "History") {
        Button(variant = ButtonVariant::Outline) {"Undo"}
        Button(variant = ButtonVariant::Outline) {"Redo"}
    }
}"#;
