//! The Combobox page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::basic::ComboboxBasicProps;
use examples::controlled::ComboboxControlledProps;
use examples::demo::ComboboxDemoProps;
use examples::groups::ComboboxGroupsProps;
use examples::rich::ComboboxRichProps;
use examples::signal::ComboboxSignalProps;
use examples::states::ComboboxStatesProps;
use examples::tags::ComboboxTagsProps;
use examples::uncontrolled::ComboboxUncontrolledProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const ROOT_PROPS: &[PropDoc] = &[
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
        "A ComboboxInput and a ComboboxContent."
    ),
];

const INPUT_PROPS: &[PropDoc] = &[
    prop!(
        "placeholder",
        "Option<String>",
        "None",
        "Shown while the field is empty."
    ),
    prop!(
        "disabled",
        "Signal<bool>",
        "false",
        "Disables the field."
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
        "class",
        "Classes",
        "—",
        "Classes merged onto the inner Input."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded to the inner Input."),
];

const CONTENT_PROPS: &[PropDoc] = &[
    prop!(
        "placement",
        "Signal<Placement>",
        "Bottom, Start",
        "Preferred position of the list relative to the field."
    ),
    prop!(
        "offset",
        "f32",
        "4.0",
        "Gap between field and list, in pixels."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the list's own. The list is at least 220px wide and at most 384px tall."
    ),
    prop!(
        "children",
        "ChildrenFn",
        "—",
        "Items, groups, labels, separators and a ComboboxEmpty."
    ),
];

const ITEM_PROPS: &[PropDoc] = &[
    prop!("value", "String", "—", "The value reported when the item is selected."),
    prop!(
        "text",
        "Option<String>",
        "the value",
        "The text the item is filtered by and announced as. Set it when the value is a code."
    ),
    prop!(
        "disabled",
        "Signal<bool>",
        "false",
        "Shown but not selectable. The arrow keys skip it."
    ),
    prop!(
        "on_select",
        "Option<UnsyncCallback<()>>",
        "None",
        "Called when the item is selected, after the value changes."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the item's own."
    ),
    prop!(
        "children",
        "ChildrenFn",
        "—",
        "The item content."
    ),
];

const PART_PROPS: &[PropDoc] = &[
    prop!(
        "label",
        "Option<String>",
        "None",
        "ComboboxGroup only. Accessible name of the group."
    ),
    prop!(
        "inset",
        "bool",
        "false",
        "ComboboxLabel only. Indents the heading to align with item text."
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
        "ComboboxGroup: its items. ComboboxLabel: the heading. ComboboxEmpty (ChildrenFn): shown when nothing matches. ComboboxSeparator has none."
    ),
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["a-z", "0-9"],
        action: "Opens and filters the list (case-insensitive substring match).",
    },
    KeyDoc {
        keys: &["↓", "↑"],
        action: "Opens the list, then moves the highlight through matching items.",
    },
    KeyDoc {
        keys: &["Home", "End"],
        action: "Moves to the first or last item when open, otherwise moves the caret.",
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
            title = "Combobox",
            lead = "A text field that filters a list of options as you type.",
            trail = vec!["Components", "Forms"],
            crates = vec!["zgui-ui::combobox"]
        ) {
            Example(min_height = "300px", files = sources!["examples/demo.rs", "examples/demo.css"]) { ComboboxDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
            }
            Section(title = "Examples") {
                Example(title = "Basic", description = "A field, a few items and an empty state.", files = sources!["examples/basic.rs"]) {
                    box(class = "b-preview b-preview--xs") { ComboboxBasic() }
                }
                Example(title = "Groups", description = "`ComboboxGroup`, `ComboboxLabel` and `ComboboxSeparator`.", files = sources!["examples/groups.rs"]) {
                    box(class = "b-preview b-preview--xs") { ComboboxGroups() }
                }
                Example(title = "Rich items", description = "Items are filtered by `text`, which can include words the item does not show. Try **auth** or **checkout**.", files = sources!["examples/rich.rs", "examples/rich.css"]) {
                    box(class = "b-preview") { ComboboxRich() }
                }
                Example(title = "Disabled", description = "A disabled item and a disabled field.", files = sources!["examples/states.rs", "examples/pair.css"]) {
                    ComboboxStates()
                }
                Example(title = "Uncontrolled", description = "Starts from `default_value`. `on_change` and `on_open_change` report changes.", files = sources!["examples/uncontrolled.rs", "examples/state.css"]) {
                    box(class = "b-preview b-preview--xs") { ComboboxUncontrolled() }
                }
                Example(title = "Shared signal", description = "Buttons and the combobox write the same `RwSignal`.", files = sources!["examples/signal.rs", "examples/state.css"]) {
                    box(class = "b-preview") { ComboboxSignal() }
                }
                Example(title = "Controlled", description = "`Binding::controlled` rejects reviewers who are on leave.", files = sources!["examples/controlled.rs", "examples/state.css"]) {
                    box(class = "b-preview") { ComboboxControlled() }
                }
                Example(title = "Several values", description = "There is no multi-select combobox. Here a controlled binding adds each choice as a badge instead of storing it.", files = sources!["examples/tags.rs", "examples/tags.css"]) {
                    ComboboxTags()
                }
            }
            Section(title = "API reference") {
                PropsTable(props = ROOT_PROPS, caption = "Combobox")
                PropsTable(props = INPUT_PROPS, caption = "ComboboxInput")
                PropsTable(props = CONTENT_PROPS, caption = "ComboboxContent")
                PropsTable(props = ITEM_PROPS, caption = "ComboboxItem")
                PropsTable(props = PART_PROPS, caption = "ComboboxGroup · ComboboxLabel · ComboboxSeparator · ComboboxEmpty")
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
                Callout(kind = CalloutKind::Note, title = "Accessibility") {
                    Prose(text = "The field is a combobox with a listbox popup. Non-matching items are not mounted. The highlighted item is the active descendant, and `ComboboxEmpty` is a polite live region.")
                }
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

let country = RwSignal::new_local(String::new());

view! {
    Combobox(value = country) {
        ComboboxInput(placeholder = "Search countries", label = "Country")
        ComboboxContent {
            ComboboxItem(value = "gb", text = "United Kingdom") {"United Kingdom"}
            ComboboxItem(value = "ie", text = "Ireland") {"Ireland"}
            ComboboxItem(value = "fr", text = "France") {"France"}
            ComboboxEmpty {"No country by that name."}
        }
    }
}"#;
