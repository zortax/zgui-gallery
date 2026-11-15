//! The Menu Parts page: the items every menu is built from.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::checkbox::MenuCheckboxesProps;
use examples::demo::MenuPartsDemoProps;
use examples::groups::MenuGroupsProps;
use examples::items::MenuItemsProps;
use examples::radio::MenuRadiosProps;
use examples::submenus::MenuSubmenusProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const ITEM: &[PropDoc] = &[
    prop!(
        "on_select",
        "Option<UnsyncCallback<()>>",
        "None",
        "Called when the item is chosen."
    ),
    prop!(
        "shortcut",
        "Option<String>",
        "None",
        "A keystroke shown at the end of the item. Does not bind the key."
    ),
    prop!(
        "disabled",
        "Signal<bool>",
        "false",
        "Disables the item. Arrow keys and typeahead skip it."
    ),
    prop!(
        "destructive",
        "bool",
        "false",
        "Colours the item and its icon with the destructive token."
    ),
    prop!(
        "inset",
        "bool",
        "false",
        "Indents the label to line up with checkbox and radio items."
    ),
    prop!(
        "close_on_select",
        "bool",
        "true",
        "Whether choosing it closes the menu and its submenus."
    ),
    prop!(
        "class / attrs",
        "Classes / Attrs",
        "—",
        "Merged onto the item (.zui-menu__item)."
    ),
    prop!(
        "children",
        "Children",
        "—",
        "An optional icon, the label and an optional MenuShortcut."
    ),
];

const CHECK: &[PropDoc] = &[
    prop!(
        "checked",
        "Binding<bool>",
        "Unbound",
        "Whether it is checked, when controlled."
    ),
    prop!(
        "default_checked",
        "bool",
        "false",
        "Whether it starts checked, when uncontrolled."
    ),
    prop!(
        "on_change",
        "Option<UnsyncCallback<bool>>",
        "None",
        "Called with the new value."
    ),
    prop!(
        "disabled",
        "Signal<bool>",
        "false",
        "Disables the item."
    ),
    prop!(
        "close_on_select",
        "bool",
        "true",
        "Whether toggling it closes the menu."
    ),
    prop!(
        "children",
        "Children",
        "—",
        "The label. The check mark sits in the inset column."
    ),
];

const RADIO_GROUP: &[PropDoc] = &[
    prop!(
        "value",
        "Binding<String>",
        "Unbound",
        "The chosen value, when controlled."
    ),
    prop!(
        "default_value",
        "Option<String>",
        "None",
        "The initial value, when uncontrolled."
    ),
    prop!(
        "on_change",
        "Option<UnsyncCallback<String>>",
        "None",
        "Called with the new value."
    ),
    prop!(
        "label",
        "Option<String>",
        "None",
        "The group's accessible name."
    ),
    prop!("children", "Children", "—", "MenuRadioItems."),
];

const RADIO_ITEM: &[PropDoc] = &[
    prop!(
        "value",
        "impl Into<String>",
        "—",
        "The group's value when this item is chosen."
    ),
    prop!(
        "disabled",
        "Signal<bool>",
        "false",
        "Disables the item."
    ),
    prop!(
        "close_on_select",
        "bool",
        "true",
        "Whether choosing it closes the menu."
    ),
    prop!(
        "children",
        "Children",
        "—",
        "The label. The dot is drawn in the inset column."
    ),
];

const STRUCTURE: &[PropDoc] = &[
    prop!(
        "MenuLabel",
        "inset: bool = false",
        "—",
        "A non-interactive heading."
    ),
    prop!(
        "MenuGroup",
        "label: Option<String>",
        "None",
        "A group of items with an accessible name."
    ),
    prop!(
        "MenuSeparator",
        "class, attrs",
        "—",
        "A rule between items. Not focusable."
    ),
    prop!(
        "MenuShortcut",
        "children",
        "—",
        "A keystroke at the end of an item, as a child instead of the shortcut prop."
    ),
];

const SUB: &[PropDoc] = &[
    prop!(
        "MenuSub · open",
        "Binding<bool>",
        "Unbound",
        "Whether the submenu is open, when controlled."
    ),
    prop!(
        "MenuSub · default_open",
        "bool",
        "false",
        "Whether it starts open."
    ),
    prop!(
        "MenuSub · on_open_change",
        "Option<UnsyncCallback<bool>>",
        "None",
        "Called when it opens or closes."
    ),
    prop!(
        "MenuSubTrigger · disabled",
        "Signal<bool>",
        "false",
        "Disables the submenu trigger."
    ),
    prop!(
        "MenuSubTrigger · inset",
        "bool",
        "false",
        "Indents the label like MenuItem's inset."
    ),
    prop!(
        "MenuSubContent · placement",
        "Signal<Placement>",
        "Right, Start",
        "Submenu position. Flips when there is no room."
    ),
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["↓"],
        action: "Next item, wrapping. Skips disabled items, labels and separators.",
    },
    KeyDoc {
        keys: &["↑"],
        action: "Previous item, wrapping to the last.",
    },
    KeyDoc {
        keys: &["Home", "End"],
        action: "First or last item.",
    },
    KeyDoc {
        keys: &["Enter", "Space"],
        action: "Chooses, toggles or selects the focused item.",
    },
    KeyDoc {
        keys: &["→"],
        action: "On a MenuSubTrigger, opens the submenu and focuses its first item.",
    },
    KeyDoc {
        keys: &["←"],
        action: "In a submenu, closes it and returns to its trigger.",
    },
    KeyDoc {
        keys: &["A–Z"],
        action: "Moves to the next item starting with the typed letters. Resets after 1 s.",
    },
    KeyDoc {
        keys: &["Escape"],
        action: "Closes the menu and restores focus.",
    },
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Menu Parts",
            lead = "The items, groups, separators and submenus shared by all menus.",
            trail = vec!["Components", "Menus"],
            crates = vec!["zgui-ui::menu"]
        ) {
            Example(files = sources!["examples/demo.rs"]) { MenuPartsDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
                Prose(text = "`DropdownMenu` and `ContextMenu` differ only in how they open. Both are filled with these parts.")
                row(class = "doc-row") {
                    PageLink(to = "dropdown-menu") {"Dropdown Menu"}
                    PageLink(to = "context-menu") {"Context Menu"}
                    PageLink(to = "menubar") {"Menubar"}
                }
            }
            Section(title = "Examples") {
                Example(title = "Items", description = "Icons, shortcuts as a prop or a child, inset labels, disabled and destructive items, and on_select.", files = sources!["examples/items.rs"]) {
                    MenuItems()
                }
                Example(title = "Checkbox items", description = "Controlled and uncontrolled checkbox items.", files = sources!["examples/checkbox.rs"]) {
                    MenuCheckboxes()
                }
                Example(title = "Radio groups", description = "A controlled group and an uncontrolled one that stays open, with a disabled choice.", files = sources!["examples/radio.rs"]) {
                    MenuRadios()
                }
                Example(title = "Groups and labels", description = "`MenuGroup` names a set of items for screen readers; `MenuLabel` adds a visible heading.", files = sources!["examples/groups.rs"]) {
                    MenuGroups()
                }
                Example(title = "Submenus", description = "Nested submenus, a controlled one placed to the left, and a disabled one.", files = sources!["examples/submenus.rs"]) {
                    MenuSubmenus()
                }
            }
            Section(title = "API reference") {
                PropsTable(props = ITEM, caption = "MenuItem")
                PropsTable(props = CHECK, caption = "MenuCheckboxItem")
                PropsTable(props = RADIO_GROUP, caption = "MenuRadioGroup")
                PropsTable(props = RADIO_ITEM, caption = "MenuRadioItem")
                PropsTable(props = STRUCTURE, caption = "MenuLabel · MenuGroup · MenuSeparator · MenuShortcut")
                PropsTable(props = SUB, caption = "MenuSub · MenuSubTrigger · MenuSubContent")
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
                Callout(kind = CalloutKind::Note, title = "Pointer and focus") {
                    Prose(text = "Hovering an item focuses it. A submenu opens after 120 ms on its trigger (OPEN_DELAY) and stays open while the pointer moves diagonally toward it.")
                }
                Callout(kind = CalloutKind::Tip, title = "Menubar items") {
                    Prose(text = "A `Menubar` has its own `MenubarItem`, `MenubarCheckboxItem` and `MenubarRadioItem`, which return focus to the bar. `MenuRadioGroup` and `MenuGroup` are shared.")
                }
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

let wrap = RwSignal::new_local(true);
view! {
    DropdownMenu {
        DropdownMenuTrigger {"View"}
        DropdownMenuContent {
            MenuLabel {"Editor"}
            MenuItem(shortcut = "Ctrl+B") {"Toggle sidebar"}
            MenuCheckboxItem(checked = wrap) {"Word wrap"}
            MenuSeparator()
            MenuSub {
                MenuSubTrigger {"Zoom"}
                MenuSubContent { MenuItem {"Zoom in"} MenuItem {"Zoom out"} }
            }
        }
    }
}"#;
