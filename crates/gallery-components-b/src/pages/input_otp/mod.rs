//! The Input OTP page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::basic::InputOtpBasicProps;
use examples::controlled::InputOtpControlledProps;
use examples::demo::InputOtpDemoProps;
use examples::groups::InputOtpGroupsProps;
use examples::label::InputOtpLabelProps;
use examples::signal::InputOtpSignalProps;
use examples::states::InputOtpStatesProps;
use examples::styled::InputOtpStyledProps;
use examples::uncontrolled::InputOtpUncontrolledProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const PROPS: &[PropDoc] = &[
    prop!(
        "value",
        "Binding<String>",
        "Unbound",
        "The code, when controlled. An RwSignal binds both ways; Binding::controlled(read, write) can rewrite or reject each keystroke."
    ),
    prop!(
        "default_value",
        "Option<String>",
        "None",
        "The initial code when uncontrolled."
    ),
    prop!(
        "on_change",
        "Option<UnsyncCallback<String>>",
        "None",
        "Called with the code after each keystroke."
    ),
    prop!(
        "on_complete",
        "Option<UnsyncCallback<String>>",
        "None",
        "Called with the code when the last box is filled."
    ),
    prop!(
        "length",
        "usize",
        "6",
        "Number of characters (and boxes)."
    ),
    prop!(
        "groups",
        "Option<Vec<usize>>",
        "None",
        "Splits the boxes into groups separated by a dash, for example vec![3, 3]."
    ),
    prop!(
        "disabled",
        "Signal<bool>",
        "false",
        "Disables the field."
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
        "The element whose text names the field."
    ),
    prop!(
        "node_ref",
        "Option<NodeRef>",
        "None",
        "Binds the field element, for focus or a Label's control."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the field's own (zui-otp). The boxes are .zui-otp__slot."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes and listeners."),
];

const PART_PROPS: &[PropDoc] = &[
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the part's own."
    ),
    prop!(
        "children",
        "Children",
        "—",
        "InputOtpGroup only. The boxes in the group."
    ),
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["Tab"],
        action: "Moves focus in or out. The field is a single tab stop.",
    },
    KeyDoc {
        keys: &["0-9", "A-Z"],
        action: "Fills the next empty box.",
    },
    KeyDoc {
        keys: &["Backspace"],
        action: "Clears the last filled box.",
    },
];

#[component]
fn Page() -> impl IntoView {
    crate::pages::preview::install();
    view! {
        DocPage(
            title = "Input OTP",
            lead = "A one-time code field with one box per character.",
            trail = vec!["Components", "Forms"],
            crates = vec!["zgui-ui::input_otp"]
        ) {
            Example(min_height = "340px", files = sources!["examples/demo.rs", "examples/demo.css"]) { InputOtpDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
            }
            Section(title = "Examples") {
                Example(title = "Basic", description = "Six boxes in one run.", files = sources!["examples/basic.rs"]) {
                    InputOtpBasic()
                }
                Example(title = "Groups and lengths", description = "`groups` splits the boxes with dashes. `length` sets the number of boxes.", files = sources!["examples/groups.rs", "examples/rows.css"]) {
                    InputOtpGroups()
                }
                Example(title = "Disabled and invalid", description = "A disabled and an invalid field.", files = sources!["examples/states.rs", "examples/rows.css"]) {
                    InputOtpStates()
                }
                Example(title = "With a label", description = "A `Label` linked with `control` and `labelled_by`.", files = sources!["examples/label.rs", "examples/label.css"]) {
                    InputOtpLabel()
                }
                Example(title = "Uncontrolled", description = "Starts from `default_value`. `on_change` reports each keystroke and `on_complete` fires when the last box is filled.", files = sources!["examples/uncontrolled.rs", "examples/state.css"]) {
                    InputOtpUncontrolled()
                }
                Example(title = "Shared signal", description = "An `RwSignal` shared with buttons that paste, fill or clear the code.", files = sources!["examples/signal.rs", "examples/state.css"]) {
                    InputOtpSignal()
                }
                Example(title = "Controlled", description = "`Binding::controlled` filters each keystroke. The PIN accepts only digits; the gift card code upper-cases letters.", files = sources!["examples/controlled.rs", "examples/state.css", "examples/rows.css"]) {
                    InputOtpControlled()
                }
                Example(title = "Custom styles", description = "Larger boxes and separate rounded tiles, styled through `.zui-otp__slot`.", files = sources!["examples/styled.rs", "examples/styled.css"]) {
                    InputOtpStyled()
                }
            }
            Section(title = "API reference") {
                PropsTable(props = PROPS, caption = "InputOtp")
                Prose(text = "`InputOtp` builds its groups from `groups`. `InputOtpGroup` and `InputOtpSeparator` are exported for custom layouts.")
                PropsTable(props = PART_PROPS, caption = "InputOtpGroup · InputOtpSeparator")
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
                Callout(kind = CalloutKind::Warning, title = "Paste") {
                    Prose(text = "Ctrl+V does not paste into the field. Add a Paste button that reads `try_use_clipboard()`, as in the shared signal example.")
                }
                Callout(kind = CalloutKind::Note, title = "Accessibility") {
                    Prose(text = "The field is announced as a single required text input whose value is the whole code. Name it with `label` or `labelled_by`, and show errors as visible text.")
                }
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

let code = RwSignal::new_local(String::new());

view! {
    InputOtp(
        value = code,
        length = 6_usize,
        groups = vec![3_usize, 3],
        label = "Verification code",
        on_complete = UnsyncCallback::new(move |code: String| verify(code))
    )
}"#;
