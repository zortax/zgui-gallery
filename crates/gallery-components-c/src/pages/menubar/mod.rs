//! The Menubar page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::demo::MenubarDemoProps;
use examples::editor::MenubarEditorProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const BAR: &[PropDoc] = &[
    prop!(
        "label",
        "Option<String>",
        "None",
        "The bar's accessible name, such as \"Main menu\"."
    ),
    prop!(
        "class / attrs",
        "Classes / Attrs",
        "—",
        "Merged onto the bar (.zui-menubar)."
    ),
    prop!(
        "children",
        "Children",
        "—",
        "MenubarMenus. Only one is open at a time."
    ),
];

const MENU: &[PropDoc] = &[
    prop!(
        "value",
        "impl Into<String>",
        "—",
        "Identifies the menu. Unique within the bar."
    ),
    prop!(
        "class / attrs",
        "Classes / Attrs",
        "—",
        "Merged onto the menu's wrapper, which carries data-state."
    ),
    prop!(
        "children",
        "Children",
        "—",
        "A MenubarTrigger and a MenubarContent."
    ),
];

const TRIGGER: &[PropDoc] = &[
    prop!(
        "class / attrs",
        "Classes / Attrs",
        "—",
        "Merged onto the trigger."
    ),
    prop!(
        "children",
        "Children",
        "—",
        "The label. Hovering it while another menu is open switches to this one."
    ),
];

const CONTENT: &[PropDoc] = &[
    prop!(
        "placement",
        "Placement",
        "Placement::BOTTOM",
        "Position relative to the trigger. For start-aligned desktop menus, use Placement::new(Side::Bottom, Align::Start)."
    ),
    prop!(
        "class / attrs",
        "Classes / Attrs",
        "—",
        "Merged onto the menu surface (.zui-menubar__content)."
    ),
    prop!(
        "children",
        "ChildrenFn",
        "—",
        "Menubar items, labels, separators, groups and MenuSub submenus. Rebuilt on every open."
    ),
];

const ITEM: &[PropDoc] = &[
    prop!(
        "on_select",
        "Option<UnsyncCallback<()>>",
        "None",
        "Called when the item is chosen. Closes the menu and returns focus to the bar."
    ),
    prop!(
        "disabled",
        "Signal<bool>",
        "false",
        "Disables the item."
    ),
    prop!(
        "shortcut",
        "Option<String>",
        "None",
        "A keystroke shown at the end of the item. Does not bind the key."
    ),
    prop!(
        "children",
        "Children",
        "—",
        "An optional icon, the label, and an optional MenubarShortcut."
    ),
];

const CHOICES: &[PropDoc] = &[
    prop!(
        "MenubarCheckboxItem · checked",
        "Binding<bool>",
        "Unbound",
        "Whether it is checked, when controlled."
    ),
    prop!(
        "MenubarCheckboxItem · default_checked",
        "bool",
        "false",
        "Whether it starts checked."
    ),
    prop!(
        "MenubarCheckboxItem · on_change",
        "Option<UnsyncCallback<bool>>",
        "None",
        "Called with the new value."
    ),
    prop!(
        "MenubarCheckboxItem · close_on_select",
        "bool",
        "false",
        "Keeps the menu open by default."
    ),
    prop!(
        "MenubarRadioItem · value",
        "impl Into<String>",
        "—",
        "The group's value when chosen."
    ),
    prop!(
        "MenubarRadioItem · close_on_select",
        "bool",
        "true",
        "Whether choosing it closes the menu."
    ),
    prop!(
        "disabled",
        "Signal<bool>",
        "false",
        "Disables the item."
    ),
];

const PARTS: &[PropDoc] = &[
    prop!("MenubarLabel", "Children", "—", "A heading inside a menu."),
    prop!(
        "MenubarSeparator",
        "class, attrs",
        "—",
        "A divider between items."
    ),
    prop!(
        "MenubarShortcut",
        "Children",
        "—",
        "A keystroke styled like the shortcut prop. As a child it sits inside the label, so prefer the prop."
    ),
    prop!(
        "MenubarGroup",
        "MenuGroup",
        "—",
        "Re-export: a named group of items."
    ),
    prop!(
        "MenubarRadioGroup",
        "MenuRadioGroup",
        "—",
        "Re-export: value, default_value, on_change, label."
    ),
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["Tab"],
        action: "The bar is a single tab stop.",
    },
    KeyDoc {
        keys: &["←", "→"],
        action: "Moves between the menu names. With a menu open, opens the neighbouring menu.",
    },
    KeyDoc {
        keys: &["↓", "Enter", "Space"],
        action: "On a name, opens its menu and focuses the first item.",
    },
    KeyDoc {
        keys: &["↑", "↓"],
        action: "In a menu, moves between items, wrapping at the ends.",
    },
    KeyDoc {
        keys: &["Home", "End"],
        action: "First or last item.",
    },
    KeyDoc {
        keys: &["A–Z"],
        action: "Typeahead to the next matching item.",
    },
    KeyDoc {
        keys: &["Escape"],
        action: "Closes the menu and returns focus to its trigger.",
    },
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Menubar",
            lead = "A visually persistent menu common in desktop applications that provides quick access to a consistent set of commands.",
            trail = vec!["Components", "Menus"],
            crates = vec!["zgui-ui::menubar"]
        ) {
            Example(files = sources!["examples/demo.rs"]) { MenubarDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
                Prose(text = "Each `MenubarMenu` needs a unique `value`. While a menu is open, hovering or arrowing to another trigger opens that menu instead.")
            }
            Section(title = "Examples") {
                Example(title = "Application window", description = "A menubar in a title bar with icons, shortcuts, checkboxes and a radio group.", files = sources!["examples/editor.rs", "examples/editor.css"]) {
                    MenubarEditor()
                }
            }
            Section(title = "API reference") {
                PropsTable(props = BAR, caption = "Menubar")
                PropsTable(props = MENU, caption = "MenubarMenu")
                PropsTable(props = TRIGGER, caption = "MenubarTrigger")
                PropsTable(props = CONTENT, caption = "MenubarContent")
                PropsTable(props = ITEM, caption = "MenubarItem")
                PropsTable(props = CHOICES, caption = "MenubarCheckboxItem · MenubarRadioItem")
                PropsTable(props = PARTS, caption = "Other parts")
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
                Callout(kind = CalloutKind::Tip, title = "Bind the shortcuts yourself") {
                    Prose(text = "`shortcut` and `MenubarShortcut` only display a key. Register it on the window, for example with a capture listener on the root, so it works while the menu is closed.")
                }
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

view! {
    Menubar(label = "Main menu") {
        MenubarMenu(value = "file") {
            MenubarTrigger {"File"}
            MenubarContent {
                MenubarItem(shortcut = "Ctrl+N") {"New"}
                MenubarSeparator()
                MenubarItem {"Quit"}
            }
        }
        MenubarMenu(value = "edit") {
            MenubarTrigger {"Edit"}
            MenubarContent { MenubarItem {"Undo"} }
        }
    }
}"#;
