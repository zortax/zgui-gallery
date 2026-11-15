//! The Textarea page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::demo::TextareaDemoProps;
use examples::disabled::TextareaDisabledProps;
use examples::form::TextareaFeedbackProps;
use examples::invalid::TextareaInvalidProps;
use examples::limit::TextareaLimitProps;
use examples::read_only::TextareaReadOnlyProps;
use examples::signal::TextareaSignalProps;
use examples::styled::TextareaStyledProps;
use examples::uncontrolled::TextareaUncontrolledProps;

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
        "Shown while the area is empty."
    ),
    prop!(
        "disabled",
        "Signal<bool>",
        "false",
        "Disables the textarea and removes it from the focus order."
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
        "Marks the textarea as required for assistive technology."
    ),
    prop!(
        "invalid",
        "Signal<bool>",
        "false",
        "Shows the error style and reports the textarea as invalid."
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
        "The element whose text names the area, usually a Label."
    ),
    prop!(
        "node_ref",
        "Option<NodeRef>",
        "None",
        "Binds the editor element, for focus or a Label's control."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the textarea's own (zui-field)."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes and listeners."),
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["Tab"],
        action: "Moves focus in or out. Tab does not insert a character.",
    },
    KeyDoc {
        keys: &["Enter"],
        action: "Inserts a line break. Does not submit a surrounding Form.",
    },
    KeyDoc {
        keys: &["↑", "↓"],
        action: "Moves the caret one line.",
    },
    KeyDoc {
        keys: &["←", "→"],
        action: "Moves the caret one character, or one word with Ctrl.",
    },
    KeyDoc {
        keys: &["Home", "End"],
        action: "Moves the caret to the start or end of the line.",
    },
    KeyDoc {
        keys: &["Ctrl+Home", "Ctrl+End"],
        action: "Moves the caret to the start or end of the text.",
    },
    KeyDoc {
        keys: &["Shift+↑", "Shift+↓"],
        action: "Extends the selection by lines.",
    },
    KeyDoc {
        keys: &["Ctrl+A"],
        action: "Selects all of the text.",
    },
    KeyDoc {
        keys: &["Ctrl+C", "Ctrl+X", "Ctrl+V"],
        action: "Copies, cuts and pastes.",
    },
    KeyDoc {
        keys: &["Ctrl+Z", "Ctrl+Shift+Z"],
        action: "Undoes and redoes an edit.",
    },
];

#[component]
fn Page() -> impl IntoView {
    crate::pages::preview::install();
    view! {
        DocPage(
            title = "Textarea",
            lead = "A multi-line text field that grows with its content.",
            trail = vec!["Components", "Forms"],
            crates = vec!["zgui-ui::textarea"]
        ) {
            Example(files = sources!["examples/demo.rs", "examples/demo.css"]) { TextareaDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
            }
            Section(title = "Examples") {
                Example(title = "Disabled", description = "Dimmed, skipped by Tab and ignores input.", files = sources!["examples/disabled.rs", "examples/states.css"]) {
                    box(class = "b-preview b-preview--md") { TextareaDisabled() }
                }
                Example(title = "Read-only", description = "Can be selected and copied, but not edited.", files = sources!["examples/read_only.rs", "examples/states.css"]) {
                    box(class = "b-preview b-preview--md") { TextareaReadOnly() }
                }
                Example(title = "Invalid", description = "`invalid` derived from the text, with an error message. Type a few more words to clear it.", files = sources!["examples/invalid.rs", "examples/states.css"]) {
                    box(class = "b-preview b-preview--md") { TextareaInvalid() }
                }
                Example(title = "Uncontrolled", description = "Starts from `default_value`. `on_change` updates a line and word count.", files = sources!["examples/uncontrolled.rs", "examples/states.css"]) {
                    box(class = "b-preview b-preview--md") { TextareaUncontrolled() }
                }
                Example(title = "Shared signal", description = "Canned reply buttons and the textarea share an `RwSignal`.", files = sources!["examples/signal.rs", "examples/signal.css"]) {
                    TextareaSignal()
                }
                Example(title = "Character limit", description = "`Binding::controlled` truncates the text at 160 characters.", files = sources!["examples/limit.rs", "examples/limit.css"]) {
                    TextareaLimit()
                }
                Example(title = "Feedback form", description = "A subject and description. Send is disabled until both are long enough.", files = sources!["examples/form.rs", "examples/form.css"]) {
                    TextareaFeedback()
                }
                Example(title = "Custom styles", description = "A taller textarea, a code editor style and a borderless style.", files = sources!["examples/styled.rs", "examples/styled.css"]) {
                    box(class = "b-preview b-preview--md") { TextareaStyled() }
                }
                Callout(kind = CalloutKind::Tip, title = "Toolbar below the text") {
                    Prose(text = "For a chat composer with buttons below the text, use `InputGroupTextarea` in an **Input Group** with a block-end addon.")
                    row(class = "doc-row") {
                        PageLink(to = "input-group") {"Input Group"}
                    }
                }
            }
            Section(title = "API reference") {
                Prose(text = "`Textarea` takes the same props as `Input`.")
                PropsTable(props = PROPS, caption = "Textarea")
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
                Callout(kind = CalloutKind::Note, title = "Accessibility") {
                    Prose(text = "Announced as a multi-line text input. Name it with a `Label` and `labelled_by`, or with `label`.")
                }
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

let notes = RwSignal::new_local(String::new());

view! {
    Textarea(value = notes, label = "Notes", placeholder = "What happened?")
}"#;
