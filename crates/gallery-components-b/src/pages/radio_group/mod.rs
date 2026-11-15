//! The Radio Group page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::appearance::RadioGroupAppearanceProps;
use examples::cards::RadioGroupCardsProps;
use examples::controlled::RadioGroupControlledProps;
use examples::demo::RadioGroupDemoProps;
use examples::horizontal::RadioGroupHorizontalProps;
use examples::signal::RadioGroupSignalProps;
use examples::states::RadioGroupStatesProps;
use examples::uncontrolled::RadioGroupUncontrolledProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const GROUP_PROPS: &[PropDoc] = &[
    prop!(
        "value",
        "Binding<String>",
        "Unbound",
        "The selected value, when controlled. An RwSignal binds both ways; Binding::controlled(read, write) can accept or reject each choice. An empty string means no selection."
    ),
    prop!(
        "default_value",
        "Option<String>",
        "None",
        "The initial value when uncontrolled."
    ),
    prop!(
        "on_change",
        "Option<UnsyncCallback<String>>",
        "None",
        "Called with the new value when the selection changes."
    ),
    prop!(
        "disabled",
        "Signal<bool>",
        "false",
        "Disables all items."
    ),
    prop!(
        "orientation",
        "Orientation",
        "Vertical",
        "Vertical uses ↑ ↓, Horizontal uses ← →, Both uses all four. From zgui_ui_primitives."
    ),
    prop!(
        "label",
        "Option<String>",
        "None",
        "Accessible name of the group."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the group's own (zui-radio-group)."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes and listeners."),
    prop!(
        "children",
        "Children",
        "—",
        "RadioGroupItems, in any layout."
    ),
];

const ITEM_PROPS: &[PropDoc] = &[
    prop!(
        "value",
        "String",
        "—",
        "The value reported when the item is selected."
    ),
    prop!(
        "disabled",
        "Signal<bool>",
        "false",
        "Disables the item. The arrow keys skip it."
    ),
    prop!(
        "invalid",
        "Signal<bool>",
        "false",
        "Shows the error style, for a required choice not yet made."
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
        "The element whose text names the item."
    ),
    prop!(
        "node_ref",
        "Option<NodeRef>",
        "None",
        "Binds the item, for a Label's control."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the item's own."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes and listeners."),
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["Tab"],
        action: "Moves focus to the selected item, or out of the group. The group is a single tab stop.",
    },
    KeyDoc {
        keys: &["↓", "↑"],
        action: "Selects the next or previous item in a vertical group.",
    },
    KeyDoc {
        keys: &["→", "←"],
        action: "Selects the next or previous item in a horizontal group.",
    },
    KeyDoc {
        keys: &["Home", "End"],
        action: "Selects the first or last item.",
    },
    KeyDoc {
        keys: &["Space"],
        action: "Selects the focused item.",
    },
];

#[component]
fn Page() -> impl IntoView {
    crate::pages::preview::install();
    view! {
        DocPage(
            title = "Radio Group",
            lead = "A set of options where only one can be selected.",
            trail = vec!["Components", "Forms"],
            crates = vec!["zgui-ui::radio_group"]
        ) {
            Example(files = sources!["examples/demo.rs", "examples/demo.css"]) { RadioGroupDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
            }
            Section(title = "Examples") {
                Example(title = "Horizontal", description = "`Orientation::Horizontal` lays the items out in a row.", files = sources!["examples/horizontal.rs", "examples/pairs.css"]) {
                    RadioGroupHorizontal()
                }
                Example(title = "Disabled and invalid", description = "A disabled item, a disabled group, and items marked invalid until a size is selected.", files = sources!["examples/states.rs", "examples/pairs.css"]) {
                    RadioGroupStates()
                }
                Example(title = "Uncontrolled", description = "Starts from `default_value`. `on_change` reports each choice.", files = sources!["examples/uncontrolled.rs", "examples/pairs.css"]) {
                    RadioGroupUncontrolled()
                }
                Example(title = "Shared signal", description = "The group and a reset button share an `RwSignal`.", files = sources!["examples/signal.rs", "examples/signal.css"]) {
                    RadioGroupSignal()
                }
                Example(title = "Controlled", description = "`Binding::controlled` rejects Public while the repository contains secrets.", files = sources!["examples/controlled.rs", "examples/pairs.css"]) {
                    RadioGroupControlled()
                }
                Example(title = "Choice cards", description = "Clickable cards that select their value through `RadioContext`.", files = sources!["examples/cards.rs", "examples/cards.css"]) {
                    RadioGroupCards()
                }
                Example(title = "Theme picker", description = "A horizontal group with a preview above each radio.", files = sources!["examples/appearance.rs", "examples/appearance.css"]) {
                    RadioGroupAppearance()
                }
            }
            Section(title = "API reference") {
                PropsTable(props = GROUP_PROPS, caption = "RadioGroup")
                PropsTable(props = ITEM_PROPS, caption = "RadioGroupItem")
                Callout(kind = CalloutKind::Note, title = "RadioContext") {
                    Prose(text = "Inside a group, `zgui_ui::radio_group::RadioContext::current()` returns the group state: `chosen()`, `is_chosen(value)`, `is_disabled()` and `choose(value)`.")
                }
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
                Callout(kind = CalloutKind::Note, title = "Accessibility") {
                    Prose(text = "Name the group with `label`, and each item with `label` or a `Label` and `labelled_by`.")
                }
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

let plan = RwSignal::new_local(String::from("monthly"));

view! {
    RadioGroup(value = plan, label = "Billing") {
        RadioGroupItem(value = "monthly", label = "Monthly")
        RadioGroupItem(value = "yearly", label = "Yearly")
    }
}"#;
