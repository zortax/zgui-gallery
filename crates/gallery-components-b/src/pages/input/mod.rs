//! The Input page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::button::InputWithButtonProps;
use examples::controlled::InputControlledProps;
use examples::demo::InputDemoProps;
use examples::disabled::InputDisabledProps;
use examples::form::InputProfileFormProps;
use examples::invalid::InputInvalidProps;
use examples::label::InputWithLabelProps;
use examples::read_only::InputReadOnlyProps;
use examples::required::InputRequiredProps;
use examples::signal::InputSignalProps;
use examples::styled::InputStyledProps;
use examples::uncontrolled::InputUncontrolledProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const PROPS: &[PropDoc] = &[
    prop!(
        "value",
        "Binding<String>",
        "Unbound",
        "The text, when controlled. An RwSignal binds both ways; Binding::controlled(read, write) can rewrite or reject each change."
    ),
    prop!(
        "default_value",
        "Option<String>",
        "None",
        "The initial text when uncontrolled."
    ),
    prop!(
        "on_change",
        "Option<UnsyncCallback<String>>",
        "None",
        "Called with the new text on every change."
    ),
    prop!(
        "placeholder",
        "Option<String>",
        "None",
        "Shown while the field is empty. Not a substitute for a label."
    ),
    prop!(
        "disabled",
        "Signal<bool>",
        "false",
        "Disables the field and removes it from the focus order."
    ),
    prop!(
        "read_only",
        "Signal<bool>",
        "false",
        "Prevents edits. The text can still be focused, selected and copied."
    ),
    prop!(
        "required",
        "Signal<bool>",
        "false",
        "Marks the field as required for assistive technology. Has no visual effect."
    ),
    prop!(
        "invalid",
        "Signal<bool>",
        "false",
        "Shows the error style and reports the field as invalid."
    ),
    prop!(
        "label",
        "Option<String>",
        "None",
        "Accessible name, when there is no visible label."
    ),
    prop!(
        "labelled_by",
        "Option<NodeRef>",
        "None",
        "The element whose text names the field, usually a Label."
    ),
    prop!(
        "node_ref",
        "Option<NodeRef>",
        "None",
        "Binds the field element, for focus, a Label's control or a form."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the field's own (zui-field)."
    ),
    prop!(
        "attrs",
        "Attrs",
        "—",
        "Forwarded attributes and listeners, for example on:key_down or a11y:description."
    ),
];

const LABEL_PROPS: &[PropDoc] = &[
    prop!(
        "control",
        "Option<NodeRef>",
        "None",
        "The control focused when the label is pressed."
    ),
    prop!(
        "node_ref",
        "Option<NodeRef>",
        "None",
        "Binds the label element, for a control's labelled_by."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the label's own."
    ),
    prop!("children", "Children", "—", "The label text."),
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["Tab"],
        action: "Moves focus into or out of the field.",
    },
    KeyDoc {
        keys: &["←", "→"],
        action: "Moves the caret one character.",
    },
    KeyDoc {
        keys: &["Ctrl+←", "Ctrl+→"],
        action: "Moves the caret one word.",
    },
    KeyDoc {
        keys: &["Home", "End"],
        action: "Moves the caret to the start or end of the line.",
    },
    KeyDoc {
        keys: &["Shift+←", "Shift+→"],
        action: "Extends the selection.",
    },
    KeyDoc {
        keys: &["Ctrl+A"],
        action: "Selects all of the text.",
    },
    KeyDoc {
        keys: &["Backspace", "Delete"],
        action: "Removes the character before or after the caret, or the selection.",
    },
    KeyDoc {
        keys: &["Ctrl+C", "Ctrl+X", "Ctrl+V"],
        action: "Copies, cuts and pastes.",
    },
    KeyDoc {
        keys: &["Ctrl+Z", "Ctrl+Shift+Z"],
        action: "Undoes and redoes an edit.",
    },
    KeyDoc {
        keys: &["Enter"],
        action: "Handled by the surrounding form, if any.",
    },
];

#[component]
fn Page() -> impl IntoView {
    crate::pages::preview::install();
    view! {
        DocPage(
            title = "Input",
            lead = "A single-line text field.",
            trail = vec!["Components", "Forms"],
            crates = vec!["zgui-ui::input", "zgui-ui::label"]
        ) {
            Example(files = sources!["examples/demo.rs", "examples/demo.css"]) { InputDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
            }
            Section(title = "Examples") {
                Example(title = "With a label", description = "Link a `Label` with `control` and `labelled_by`. Without a visible label, pass a `label` string.", files = sources!["examples/label.rs", "examples/label.css"]) {
                    box(class = "b-preview") { InputWithLabel() }
                }
                Example(title = "Disabled", description = "Dimmed, skipped by Tab and ignores input.", files = sources!["examples/disabled.rs"]) {
                    box(class = "b-preview") { InputDisabled() }
                }
                Example(title = "Read-only", description = "Can be focused, selected and copied, but not edited.", files = sources!["examples/read_only.rs", "examples/read_only.css"]) {
                    box(class = "b-preview") { InputReadOnly() }
                }
                Example(title = "Invalid", description = "`invalid` derived from the value.", files = sources!["examples/invalid.rs", "examples/invalid.css"]) {
                    box(class = "b-preview") { InputInvalid() }
                }
                Example(title = "Required", description = "`required` is only announced to assistive technology, so mark the label visually too.", files = sources!["examples/required.rs", "examples/required.css"]) {
                    box(class = "b-preview") { InputRequired() }
                }
                Example(title = "Uncontrolled", description = "Without `value`, the field starts from `default_value`. `on_change` reports each change.", files = sources!["examples/uncontrolled.rs", "examples/state.css"]) {
                    box(class = "b-preview") { InputUncontrolled() }
                }
                Example(title = "Shared signal", description = "An `RwSignal` bound both ways.", files = sources!["examples/signal.rs", "examples/state.css"]) {
                    box(class = "b-preview") { InputSignal() }
                }
                Example(title = "Controlled", description = "`Binding::controlled(read, write)` lets the parent rewrite or reject each change. This coupon field keeps letters and digits, upper-cases them and stops at ten characters.", files = sources!["examples/controlled.rs", "examples/state.css"]) {
                    box(class = "b-preview") { InputControlled() }
                }
                Example(title = "With a button", description = "Enter in the field and the button both submit.", files = sources!["examples/button.rs", "examples/button.css"]) {
                    InputWithButton()
                }
                Example(title = "Profile form", description = "Several labelled fields sharing a helper component.", files = sources!["examples/form.rs", "examples/form.css"]) {
                    InputProfileForm()
                }
                Example(title = "Custom styles", description = "`Input` has no `size` prop. Use a class to change its height, shape or fill.", files = sources!["examples/styled.rs", "examples/styled.css"]) {
                    box(class = "b-preview") { InputStyled() }
                }
                Callout(kind = CalloutKind::Tip, title = "Related") {
                    Prose(text = "For icons, units or buttons inside the field, use **Input Group**. For labels, descriptions and errors, use **Field**. For validation, use **Form**.")
                    row(class = "doc-row") {
                        PageLink(to = "input-group") {"Input Group"}
                        PageLink(to = "field") {"Field"}
                        PageLink(to = "form") {"Form"}
                    }
                }
            }
            Section(title = "API reference") {
                PropsTable(props = PROPS, caption = "Input")
                PropsTable(props = LABEL_PROPS, caption = "Label")
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
                Callout(kind = CalloutKind::Note, title = "Accessibility") {
                    Prose(text = "Name every field with a `Label` and `labelled_by`, or with `label`. A placeholder is not a name. Pair `invalid` with a visible error message.")
                }
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

let email = RwSignal::new_local(String::new());

view! {
    Input(value = email, label = "Email", placeholder = "you@example.com")
}"#;
