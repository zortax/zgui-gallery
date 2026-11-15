//! The Settings page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::controlled::SettingsControlledProps;
use examples::demo::SettingsDemoProps;
use examples::items::SettingsItemsProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const SETTINGS: &[PropDoc] = &[
    prop!(
        "page",
        "Binding<String>",
        "—",
        "Controlled current page. A writable signal is updated on change."
    ),
    prop!(
        "default_page",
        "String",
        "\"\"",
        "Initial page, when uncontrolled."
    ),
    prop!(
        "on_page_change",
        "Option<UnsyncCallback<String>>",
        "None",
        "Called with the new page when it changes."
    ),
    prop!(
        "label",
        "Option<String>",
        "None",
        "The accessible name of the settings group."
    ),
    prop!(
        "node_ref",
        "Option<NodeRef>",
        "None",
        "Binds the root element."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the root's own. The root sets data-page to the current page."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
    prop!(
        "children",
        "Children",
        "—",
        "One SettingsPages and one SettingsPane per page."
    ),
];

const PAGES: &[PropDoc] = &[
    prop!(
        "label",
        "Option<String>",
        "None",
        "The accessible name of the list, when the root has none."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the list's own. The list is 200px wide."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
    prop!("children", "Children", "—", "SettingsPage entries."),
];

const PAGE_PART: &[PropDoc] = &[
    prop!(
        "value",
        "String",
        "—",
        "The pane this entry shows. Required."
    ),
    prop!(
        "disabled",
        "Signal<bool>",
        "false",
        "Dims the entry. The arrow keys skip it."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the entry's own. Sets data-state=\"active\" or \"inactive\"."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes and listeners."),
    prop!(
        "children",
        "Children",
        "—",
        "The entry's name, optionally with an icon."
    ),
];

const PANE: &[PropDoc] = &[
    prop!(
        "value",
        "String",
        "—",
        "The entry that shows this pane. Required."
    ),
    prop!(
        "keep_mounted",
        "bool",
        "false",
        "Keeps the content mounted while another pane is shown."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the pane's own."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
    prop!(
        "children",
        "ChildrenFn",
        "—",
        "The groups. Rebuilt each time the pane is shown unless keep_mounted is set."
    ),
];

const GROUP: &[PropDoc] = &[
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after its own. SettingsGroupLabel and SettingsGroupDescription take the same props."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
    prop!(
        "children",
        "Children",
        "—",
        "A SettingsGroupLabel, an optional SettingsGroupDescription and SettingsItems."
    ),
];

const ITEM: &[PropDoc] = &[
    prop!(
        "label",
        "String",
        "—",
        "What the setting is called. Required."
    ),
    prop!(
        "description",
        "Option<String>",
        "None",
        "A line of text under the label."
    ),
    prop!(
        "disabled",
        "Signal<bool>",
        "false",
        "Dims the row. Disable the control too."
    ),
    prop!(
        "control",
        "Option<NodeRef>",
        "None",
        "The control element. Pressing the label focuses it."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the item's own."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
    prop!(
        "children",
        "Children",
        "—",
        "The control, placed at the trailing edge. Spread {..use_settings_item_attrs()} onto it."
    ),
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["Tab"],
        action: "Moves into the page list, then to the pane and its controls.",
    },
    KeyDoc {
        keys: &["↓", "↑"],
        action: "Moves to the next or previous page and shows it, wrapping at the ends. Skips disabled pages.",
    },
    KeyDoc {
        keys: &["Home", "End"],
        action: "Moves to the first or last page.",
    },
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Settings",
            lead = "A preferences layout with a page list, one pane per page and grouped setting rows.",
            trail = vec!["Components", "Navigation"],
            crates = vec!["zgui-ui::settings"]
        ) {
            Example(files = sources!["examples/demo.rs", "examples/demo.css"]) { SettingsDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
                Prose(text = "Spread `{..use_settings_item_attrs()}` onto each control inside a `SettingsItem` so it is labelled and described by the item. Without it, a switch is announced only as \"switch\".")
            }
            Section(title = "Examples") {
                Example(
                    title = "Controlled",
                    description = "The current page in an RwSignal<String>, set from outside.",
                    files = sources!["examples/controlled.rs", "examples/controlled.css"]
                ) { SettingsControlled() }
                Example(
                    title = "Items",
                    description = "Inputs, switches, sliders, toggle groups and buttons as controls, a disabled item, and a label that focuses its control.",
                    files = sources!["examples/items.rs", "examples/items.css"]
                ) { SettingsItems() }
            }
            Section(title = "API reference") {
                PropsTable(props = SETTINGS, caption = "Settings")
                PropsTable(props = PAGES, caption = "SettingsPages")
                PropsTable(props = PAGE_PART, caption = "SettingsPage")
                PropsTable(props = PANE, caption = "SettingsPane")
                PropsTable(props = GROUP, caption = "SettingsGroup")
                PropsTable(props = ITEM, caption = "SettingsItem")
                Prose(text = "`use_settings_item()` returns the enclosing `SettingsItemContext` with `label()`, `description()` and `control()`, or `None` outside an item. `use_settings_item_attrs()` returns the attributes that label a control by its item.")
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
                Callout(kind = CalloutKind::Note, title = "Accessibility") {
                    Prose(text = "The page list is a vertical `TabList` and each pane is a `TabPanel` labelled by its entry. Groups are named by their label and described by their description.")
                }
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

let dark = RwSignal::new_local(true);

view! {
    Settings(default_page = "appearance", label = "Preferences") {
        SettingsPages {
            SettingsPage(value = "appearance") {"Appearance"}
        }
        SettingsPane(value = "appearance") {
            SettingsGroup {
                SettingsGroupLabel {"Theme"}
                SettingsItem(label = "Dark mode", description = "Use dark colours.") {
                    Switch(checked = dark, {..use_settings_item_attrs()})
                }
            }
        }
    }
}"#;
