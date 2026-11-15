//! The Label page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::controls::LabelControlsProps;
use examples::demo::LabelDemoProps;
use examples::disabled::LabelDisabledProps;
use examples::form::LabelFormProps;
use examples::input::LabelWithInputProps;
use examples::required::LabelMarksProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const LABEL: &[PropDoc] = &[
    prop!(
        "control",
        "Option<NodeRef>",
        "None",
        "The control to focus when the label is pressed."
    ),
    prop!(
        "node_ref",
        "Option<NodeRef>",
        "None",
        "Binds the label element, for the control's labelled_by."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the label's own."
    ),
    prop!(
        "attrs",
        "Attrs",
        "—",
        "Forwarded attributes. attr:data-disabled dims the label."
    ),
    prop!(
        "children",
        "Children",
        "—",
        "The text, and optional marks such as an asterisk or a badge."
    ),
];

const KEYS: &[KeyDoc] = &[KeyDoc {
    keys: &["Tab"],
    action: "Labels are not focusable; Tab moves to the control.",
}];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Label",
            lead = "Renders an accessible label associated with controls.",
            trail = vec!["Components", "Forms"],
            crates = vec!["zgui-ui::label"]
        ) {
            Example(files = sources!["examples/demo.rs", "examples/label.css"]) { LabelDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
                Prose(text = "Link the two both ways: the control's `labelled_by` gives it its accessible name, and the label's `control` sets what a press on the label focuses. Both take a `NodeRef`.")
            }
            Section(title = "Examples") {
                Example(title = "With an input", description = "A label above a text field.", files = sources!["examples/input.rs", "examples/label.css"]) {
                    LabelWithInput()
                }
                Example(title = "Marks", description = "Required and optional marks, a badge and a help tooltip.", files = sources!["examples/required.rs", "examples/label.css"]) {
                    LabelMarks()
                }
                Example(title = "Switches and radios", description = "Labels for a switch and radio items.", files = sources!["examples/controls.rs", "examples/label.css"]) {
                    LabelControls()
                }
                Example(title = "Disabled", description = "Turn the switch off to enable the field. The label is dimmed with `data-disabled`.", files = sources!["examples/disabled.rs", "examples/label.css"]) {
                    LabelDisabled()
                }
                Example(title = "Horizontal form", description = "Labels in their own column.", files = sources!["examples/form.rs", "examples/form.css"]) {
                    LabelForm()
                }
            }
            Section(title = "API reference") {
                PropsTable(props = LABEL, caption = "Label")
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
            }
            Section(title = "Accessibility") {
                Prose(text = "Pressing a label focuses its control but does not activate it, so a label does not toggle a checkbox. Without a visible label, name the control with its `label` prop or `a11y:label`. A placeholder is not a label.")
                Callout(kind = CalloutKind::Note, title = "Form fields") {
                    Prose(text = "Field and Form combine a label with a description, an error message and validation.")
                    row(class = "doc-row") {
                        PageLink(to = "field") {"Field"}
                        PageLink(to = "form") {"Form"}
                        PageLink(to = "input") {"Input"}
                    }
                }
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

let email = NodeRef::new();
let email_label = NodeRef::new();

view! {
    Label(node_ref = email_label, control = email) {"Email"}
    Input(node_ref = email, labelled_by = email_label)
}"#;
