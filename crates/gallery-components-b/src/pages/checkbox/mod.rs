//! The Checkbox page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::cards::CheckboxCardsProps;
use examples::controlled::CheckboxControlledProps;
use examples::demo::CheckboxDemoProps;
use examples::inbox::CheckboxInboxProps;
use examples::label::CheckboxLabelProps;
use examples::parent::CheckboxParentProps;
use examples::signal::CheckboxSignalProps;
use examples::states::CheckboxStatesProps;
use examples::uncontrolled::CheckboxUncontrolledProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const PROPS: &[PropDoc] = &[
    prop!(
        "checked",
        "Binding<Checked>",
        "Unbound",
        "The state, when controlled. An RwSignal<Checked> binds both ways; Binding::controlled(read, write) maps another model, such as a bool, to Checked and back."
    ),
    prop!(
        "default_checked",
        "Checked",
        "Checked::No",
        "The initial state when uncontrolled."
    ),
    prop!(
        "on_change",
        "Option<UnsyncCallback<Checked>>",
        "None",
        "Called with the new state after each press."
    ),
    prop!(
        "disabled",
        "Signal<bool>",
        "false",
        "Dims the box and removes it from the focus order."
    ),
    prop!(
        "invalid",
        "Signal<bool>",
        "false",
        "Shows the error style and reports the box as invalid."
    ),
    prop!(
        "labelled_by",
        "Option<NodeRef>",
        "None",
        "The element whose text names the box, usually a Label."
    ),
    prop!(
        "node_ref",
        "Option<NodeRef>",
        "None",
        "Binds the box, for a Label's control or a form."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the box's own (zui-checkbox)."
    ),
    prop!(
        "attrs",
        "Attrs",
        "—",
        "Forwarded attributes and listeners. Name a box without a visible label with a11y:label."
    ),
];

const CHECKED_PROPS: &[PropDoc] = &[
    prop!(
        "Checked::No",
        "Checked",
        "default",
        "Not ticked. data-state is unchecked."
    ),
    prop!(
        "Checked::Yes",
        "Checked",
        "—",
        "Ticked. Matches :checked; data-state is checked."
    ),
    prop!(
        "Checked::Mixed",
        "Checked",
        "—",
        "Partly ticked. Matches :indeterminate and is announced as mixed. A press makes it Yes."
    ),
    prop!(
        "toggled()",
        "fn(self) -> Checked",
        "—",
        "The state after a press: No and Mixed become Yes, Yes becomes No."
    ),
    prop!(
        "is_checked() · is_mixed()",
        "fn(self) -> bool",
        "—",
        "Whether it is Yes or Mixed."
    ),
    prop!("From<bool>", "impl", "—", "true is Yes, false is No."),
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["Space"],
        action: "Toggles the focused checkbox.",
    },
    KeyDoc {
        keys: &["Enter"],
        action: "Toggles the focused checkbox. It does not submit a form.",
    },
    KeyDoc {
        keys: &["Tab"],
        action: "Moves to the next control. Each checkbox is its own tab stop.",
    },
];

#[component]
fn Page() -> impl IntoView {
    crate::pages::preview::install();
    view! {
        DocPage(
            title = "Checkbox",
            lead = "A control that toggles between checked, unchecked and mixed.",
            trail = vec!["Components", "Forms"],
            crates = vec!["zgui-ui::checkbox"]
        ) {
            Example(files = sources!["examples/demo.rs", "examples/demo.css"]) { CheckboxDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
            }
            Section(title = "Examples") {
                Example(title = "States", description = "Unchecked, checked, mixed, disabled and invalid.", files = sources!["examples/states.rs", "examples/states.css"]) {
                    CheckboxStates()
                }
                Example(title = "With a label", description = "A `Label` linked to the box. Clicking a label only focuses its control, so handle the press if it should toggle too.", files = sources!["examples/label.rs", "examples/label.css"]) {
                    CheckboxLabel()
                }
                Example(title = "Uncontrolled", description = "Starts from `default_checked`. `on_change` reports each press.", files = sources!["examples/uncontrolled.rs", "examples/state.css"]) {
                    CheckboxUncontrolled()
                }
                Example(title = "Shared signal", description = "Two boxes and two buttons share one `RwSignal<Checked>`.", files = sources!["examples/signal.rs", "examples/state.css"]) {
                    CheckboxSignal()
                }
                Example(title = "Controlled", description = "`Binding::controlled` maps a `bool` to `Checked`. Turning backups off asks for confirmation first.", files = sources!["examples/controlled.rs", "examples/state.css"]) {
                    CheckboxControlled()
                }
                Example(title = "Select all", description = "A parent checkbox is `Mixed` when only some children are ticked. Pressing it ticks or clears all of them.", files = sources!["examples/parent.rs", "examples/parent.css"]) {
                    CheckboxParent()
                }
                Example(title = "Selecting rows", description = "A header checkbox, row checkboxes and bulk actions that enable when rows are selected.", files = sources!["examples/inbox.rs", "examples/inbox.css"]) {
                    CheckboxInbox()
                }
                Example(title = "Checkbox cards", description = "The whole card is clickable. The checkbox inside only displays the state.", files = sources!["examples/cards.rs", "examples/cards.css"]) {
                    CheckboxCards()
                }
            }
            Section(title = "API reference") {
                PropsTable(props = PROPS, caption = "Checkbox")
                PropsTable(props = CHECKED_PROPS, caption = "Checked")
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
                Callout(kind = CalloutKind::Note, title = "Accessibility") {
                    Prose(text = "`Checked::Mixed` is announced as mixed. Name each box with a `Label` and `labelled_by`, or with `a11y:label`.")
                }
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

let terms = RwSignal::new_local(Checked::No);

view! {
    Checkbox(checked = terms, a11y:label = "Accept the terms")
}"#;
