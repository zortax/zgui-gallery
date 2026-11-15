//! The Native Select page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::controlled::NativeSelectControlledProps;
use examples::demo::NativeSelectDemoProps;
use examples::disabled::NativeSelectDisabledProps;
use examples::groups::NativeSelectGroupsProps;
use examples::invalid::NativeSelectInvalidProps;
use examples::signal::NativeSelectSignalProps;
use examples::sizes::NativeSelectSizesProps;
use examples::toolbar::NativeSelectToolbarProps;
use examples::uncontrolled::NativeSelectUncontrolledProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const PROPS: &[PropDoc] = &[
    prop!(
        "value",
        "Binding<String>",
        "Unbound",
        "The selected value, when controlled. An RwSignal binds both ways; Binding::controlled(read, write) can accept or reject each choice."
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
        "placeholder",
        "Option<String>",
        "None",
        "Shown while nothing is selected, instead of the first option."
    ),
    prop!(
        "size",
        "NativeSelectSize",
        "Md",
        "Md (34px) or Sm (30px)."
    ),
    prop!(
        "disabled",
        "Signal<bool>",
        "false",
        "Disables the control."
    ),
    prop!(
        "invalid",
        "Signal<bool>",
        "false",
        "Shows the error style and reports the select as invalid."
    ),
    prop!(
        "node_ref",
        "Option<NodeRef>",
        "None",
        "Binds the control, for focus or a Label's control."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the control's own (zui-native-select)."
    ),
    prop!(
        "attrs",
        "Attrs",
        "—",
        "Forwarded to the control. Name it with a11y:label or a11y:labelled_by."
    ),
    prop!(
        "children",
        "ChildrenFn",
        "—",
        "NativeSelectOption and NativeSelectOptGroup. Rebuilt each time the list opens."
    ),
];

const OPTION_PROPS: &[PropDoc] = &[
    prop!("value", "String", "—", "The value reported when the option is selected."),
    prop!(
        "text",
        "Option<String>",
        "None",
        "The option's text, when it differs from the rendered content."
    ),
    prop!(
        "disabled",
        "bool",
        "false",
        "Shown but not selectable. The arrow keys skip it."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the option's own."
    ),
    prop!("children", "Children", "—", "The option's text."),
];

const GROUP_PROPS: &[PropDoc] = &[
    prop!(
        "label",
        "String",
        "—",
        "The group heading and accessible name."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the group's own."
    ),
    prop!("children", "Children", "—", "The options in the group."),
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["Space", "Enter"],
        action: "Opens the list.",
    },
    KeyDoc {
        keys: &["↓", "↑"],
        action: "Opens the list, then moves the highlight, skipping disabled options.",
    },
    KeyDoc {
        keys: &["Home", "End"],
        action: "Moves to the first or last option.",
    },
    KeyDoc {
        keys: &["PageUp", "PageDown"],
        action: "Moves ten options.",
    },
    KeyDoc {
        keys: &["Enter"],
        action: "Selects the highlighted option and closes the list.",
    },
    KeyDoc {
        keys: &["Esc"],
        action: "Closes the list.",
    },
    KeyDoc {
        keys: &["Tab"],
        action: "Moves focus out and closes the list.",
    },
];

#[component]
fn Page() -> impl IntoView {
    crate::pages::preview::install();
    view! {
        DocPage(
            title = "Native Select",
            lead = "A compact select with plain-text options, for toolbars, table footers and dense layouts.",
            trail = vec!["Components", "Forms"],
            crates = vec!["zgui-ui::native_select"]
        ) {
            Example(min_height = "260px", files = sources!["examples/demo.rs", "examples/demo.css"]) { NativeSelectDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
            }
            Section(title = "Examples") {
                Example(title = "Sizes", description = "`Sm` and the default `Md`.", files = sources!["examples/sizes.rs"]) {
                    NativeSelectSizes()
                }
                Example(title = "Option groups", description = "`NativeSelectOptGroup` adds headings to groups of options.", files = sources!["examples/groups.rs"]) {
                    NativeSelectGroups()
                }
                Example(title = "Disabled", description = "Disabled options and a disabled select.", files = sources!["examples/disabled.rs"]) {
                    NativeSelectDisabled()
                }
                Example(title = "Invalid", description = "A `placeholder`, with `invalid` derived from the empty value.", files = sources!["examples/invalid.rs", "examples/invalid.css"]) {
                    box(class = "b-preview") { NativeSelectInvalid() }
                }
                Example(title = "Uncontrolled", description = "Starts from `default_value`. `on_change` reports each choice.", files = sources!["examples/uncontrolled.rs", "examples/state.css"]) {
                    NativeSelectUncontrolled()
                }
                Example(title = "Shared signal", description = "A sort control writes an `RwSignal` that the list reads.", files = sources!["examples/signal.rs", "examples/signal.css"]) {
                    NativeSelectSignal()
                }
                Example(title = "Controlled", description = "`Binding::controlled` rejects the Enterprise plan.", files = sources!["examples/controlled.rs", "examples/state.css"]) {
                    NativeSelectControlled()
                }
                Example(title = "Table footer", description = "A rows-per-page select next to pagination buttons.", files = sources!["examples/toolbar.rs", "examples/toolbar.css"]) {
                    NativeSelectToolbar()
                }
            }
            Section(title = "API reference") {
                PropsTable(props = PROPS, caption = "NativeSelect")
                PropsTable(props = OPTION_PROPS, caption = "NativeSelectOption")
                PropsTable(props = GROUP_PROPS, caption = "NativeSelectOptGroup")
                Callout(kind = CalloutKind::Tip, title = "Native Select or Select") {
                    Prose(text = "Use **Select** for options with icons, descriptions or custom content, and **Combobox** for long lists that need filtering.")
                    row(class = "doc-row") {
                        PageLink(to = "select") {"Select"}
                        PageLink(to = "combobox") {"Combobox"}
                    }
                }
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
                Callout(kind = CalloutKind::Note, title = "Accessibility") {
                    Prose(text = "The control is a combobox with a listbox popup. Focus stays on the control and the highlighted option is the active descendant. Name it with `a11y:label`, or a `Label` and `a11y:labelled_by`.")
                }
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

let orientation = RwSignal::new_local(String::from("portrait"));

view! {
    NativeSelect(value = orientation, a11y:label = "Orientation") {
        NativeSelectOption(value = "portrait") {"Portrait"}
        NativeSelectOption(value = "landscape") {"Landscape"}
    }
}"#;
