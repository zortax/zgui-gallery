//! The Select page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::controlled::SelectControlledProps;
use examples::demo::SelectDemoProps;
use examples::groups::SelectGroupsProps;
use examples::open::SelectOpenProps;
use examples::rich::SelectRichProps;
use examples::scroll::SelectScrollProps;
use examples::settings::SelectSettingsProps;
use examples::signal::SelectSignalProps;
use examples::sizes::SelectSizesProps;
use examples::states::SelectStatesProps;
use examples::uncontrolled::SelectUncontrolledProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const SELECT_PROPS: &[PropDoc] = &[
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
        "open",
        "Binding<bool>",
        "Unbound",
        "Whether the list is open, when controlled."
    ),
    prop!(
        "default_open",
        "bool",
        "false",
        "Whether the list starts open."
    ),
    prop!(
        "on_open_change",
        "Option<UnsyncCallback<bool>>",
        "None",
        "Called when the list opens or closes."
    ),
    prop!(
        "children",
        "Children",
        "—",
        "A SelectTrigger and a SelectContent."
    ),
];

const TRIGGER_PROPS: &[PropDoc] = &[
    prop!(
        "size",
        "SelectTriggerSize",
        "Md",
        "Md (34px) or Sm (30px)."
    ),
    prop!(
        "disabled",
        "Signal<bool>",
        "false",
        "Disables the trigger."
    ),
    prop!(
        "invalid",
        "Signal<bool>",
        "false",
        "Shows the error style and reports the select as invalid."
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
        "The element whose text names the select."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the trigger's own (zui-select). The trigger sizes to its content unless a class sets a width."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes and listeners."),
    prop!(
        "children",
        "Children",
        "—",
        "Usually a SelectValue. A chevron is appended."
    ),
];

const VALUE_PROPS: &[PropDoc] = &[
    prop!(
        "placeholder",
        "Option<String>",
        "None",
        "Shown while nothing is selected."
    ),
    prop!("class", "Classes", "—", "Classes merged after the value's own."),
];

const CONTENT_PROPS: &[PropDoc] = &[
    prop!(
        "placement",
        "Signal<Placement>",
        "Bottom, Start",
        "Preferred position of the list relative to the trigger."
    ),
    prop!(
        "offset",
        "f32",
        "4.0",
        "Gap between trigger and list, in pixels."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the list's own. Set a max-height here for long lists."
    ),
    prop!(
        "children",
        "ChildrenFn",
        "—",
        "Items, groups, labels and separators. Rebuilt each time the list opens."
    ),
];

const ITEM_PROPS: &[PropDoc] = &[
    prop!("value", "String", "—", "The value reported when the item is selected."),
    prop!(
        "text",
        "Option<String>",
        "None",
        "The text the trigger shows for this item, when the item has richer content."
    ),
    prop!(
        "disabled",
        "Signal<bool>",
        "false",
        "Shown but not selectable. The arrow keys skip it."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the item's own."
    ),
    prop!(
        "children",
        "Children",
        "—",
        "The item content."
    ),
];

const PART_PROPS: &[PropDoc] = &[
    prop!(
        "label",
        "Option<String>",
        "None",
        "SelectGroup only. Accessible name of the group."
    ),
    prop!(
        "inset",
        "bool",
        "false",
        "SelectLabel only. Indents the heading to align with item text."
    ),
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
        "SelectGroup: its items. SelectLabel: the heading. SelectSeparator has none."
    ),
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["Space", "Enter"],
        action: "Opens the list.",
    },
    KeyDoc {
        keys: &["↓", "↑"],
        action: "Opens the list, then moves the highlight, skipping disabled items.",
    },
    KeyDoc {
        keys: &["Home", "End"],
        action: "Moves to the first or last item.",
    },
    KeyDoc {
        keys: &["PageUp", "PageDown"],
        action: "Moves ten items.",
    },
    KeyDoc {
        keys: &["Enter"],
        action: "Selects the highlighted item and closes the list.",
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
            title = "Select",
            lead = "Displays a list of options in a popup to pick from.",
            trail = vec!["Components", "Forms"],
            crates = vec!["zgui-ui::select"]
        ) {
            Example(min_height = "260px", files = sources!["examples/demo.rs", "examples/demo.css"]) { SelectDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
            }
            Section(title = "Examples") {
                Example(title = "Sizes", description = "`SelectTriggerSize::Sm` and the default `Md`.", files = sources!["examples/sizes.rs", "examples/widths.css"]) {
                    SelectSizes()
                }
                Example(title = "Groups", description = "`SelectGroup`, `SelectLabel` and `SelectSeparator`.", files = sources!["examples/groups.rs", "examples/widths.css"]) {
                    SelectGroups()
                }
                Example(title = "Rich items", description = "Items with icons and descriptions. `text` sets what the trigger shows.", files = sources!["examples/rich.rs", "examples/rich.css"]) {
                    SelectRich()
                }
                Example(title = "Disabled and invalid", description = "A disabled item, a disabled trigger and an invalid trigger.", files = sources!["examples/states.rs", "examples/widths.css"]) {
                    SelectStates()
                }
                Example(title = "Scrolling list", description = "A long list in a `SelectContent` with a `max-height`.", files = sources!["examples/scroll.rs", "examples/scroll.css"]) {
                    SelectScroll()
                }
                Example(title = "Uncontrolled", description = "Starts from `default_value`. `on_change` and `on_open_change` report changes.", files = sources!["examples/uncontrolled.rs", "examples/state.css"]) {
                    SelectUncontrolled()
                }
                Example(title = "Shared signal", description = "The select and a reset button share an `RwSignal`.", files = sources!["examples/signal.rs", "examples/signal.css"]) {
                    SelectSignal()
                }
                Example(title = "Controlled", description = "`Binding::controlled` rejects Production until the checkbox is ticked.", files = sources!["examples/controlled.rs", "examples/state.css"]) {
                    SelectControlled()
                }
                Example(title = "Controlled open state", description = "`open` bound to an `RwSignal`, opened from a button.", files = sources!["examples/open.rs", "examples/state.css"]) {
                    SelectOpen()
                }
                Example(title = "Settings", description = "Selects in a settings card.", files = sources!["examples/settings.rs", "examples/settings.css"]) {
                    SelectSettings()
                }
            }
            Section(title = "API reference") {
                PropsTable(props = SELECT_PROPS, caption = "Select")
                PropsTable(props = TRIGGER_PROPS, caption = "SelectTrigger")
                PropsTable(props = VALUE_PROPS, caption = "SelectValue")
                PropsTable(props = CONTENT_PROPS, caption = "SelectContent")
                PropsTable(props = ITEM_PROPS, caption = "SelectItem")
                PropsTable(props = PART_PROPS, caption = "SelectGroup · SelectLabel · SelectSeparator")
                Callout(kind = CalloutKind::Note, title = "Items are built twice") {
                    Prose(text = "While the list is closed, `SelectContent` builds its items off-screen to read the selected item's text. Keep side effects out of item bodies.")
                }
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
                Callout(kind = CalloutKind::Note, title = "Accessibility") {
                    Prose(text = "The trigger is a combobox with a listbox popup. Focus stays on the trigger and the highlighted item is the active descendant. Name it with `label` or `labelled_by`.")
                }
                Callout(kind = CalloutKind::Tip, title = "Long lists") {
                    Prose(text = "For long lists, use a **Combobox** so people can type to filter.")
                    row(class = "doc-row") {
                        PageLink(to = "combobox") {"Combobox"}
                        PageLink(to = "native-select") {"Native Select"}
                    }
                }
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

let currency = RwSignal::new_local(String::from("eur"));

view! {
    Select(value = currency) {
        SelectTrigger(label = "Currency") { SelectValue(placeholder = "Choose one") }
        SelectContent {
            SelectItem(value = "gbp") {"Pound sterling"}
            SelectItem(value = "eur") {"Euro"}
            SelectItem(value = "usd") {"US dollar"}
        }
    }
}"#;
