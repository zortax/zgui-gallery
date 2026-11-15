//! The Dropdown Menu page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::checkboxes::DropdownMenuCheckboxesProps;
use examples::controlled::DropdownMenuControlledProps;
use examples::demo::DropdownMenuDemoProps;
use examples::placement::DropdownMenuPlacementProps;
use examples::radio::DropdownMenuRadioProps;
use examples::row_actions::DropdownMenuRowActionsProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const ROOT: &[PropDoc] = &[
    prop!(
        "open",
        "Binding<bool>",
        "Unbound",
        "Whether it is open. A writable signal is kept in sync; with Binding::controlled the caller applies every change."
    ),
    prop!(
        "default_open",
        "bool",
        "false",
        "Whether it starts open, when uncontrolled."
    ),
    prop!(
        "on_open_change",
        "Option<UnsyncCallback<bool>>",
        "None",
        "Called when the menu opens or closes on its own, including when an item is chosen."
    ),
    prop!("children", "Children", "—", "The trigger and the content."),
];

const TRIGGER: &[PropDoc] = &[
    prop!(
        "variant",
        "ButtonVariant",
        "Default",
        "The button style of the trigger."
    ),
    prop!(
        "size",
        "ButtonSize",
        "Md",
        "The button size of the trigger."
    ),
    prop!(
        "disabled",
        "Signal<bool>",
        "false",
        "Disables the trigger."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the button's own."
    ),
    prop!(
        "attrs",
        "Attrs",
        "—",
        "Forwarded attributes. Give an icon-only trigger an a11y:label."
    ),
    prop!("children", "Children", "—", "The label or icon."),
];

const CONTENT: &[PropDoc] = &[
    prop!(
        "placement",
        "Signal<Placement>",
        "Bottom, Start",
        "Preferred position: Placement::new(Side, Align). Flips and shifts to stay in the window."
    ),
    prop!(
        "offset",
        "f32",
        "4.0",
        "The gap between the trigger and the menu, in pixels."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the menu's own (.zui-menu)."
    ),
    prop!(
        "attrs",
        "Attrs",
        "—",
        "Forwarded to the menu surface."
    ),
    prop!(
        "children",
        "ChildrenFn",
        "—",
        "Menu parts: items, checkbox and radio items, groups, labels, separators and submenus. Rebuilt on every open."
    ),
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["Enter"],
        action: "On the trigger, opens the menu and focuses the first item. On an item, chooses it.",
    },
    KeyDoc {
        keys: &["Space"],
        action: "On the trigger, opens the menu. On an item, chooses it.",
    },
    KeyDoc {
        keys: &["↓"],
        action: "On the trigger, opens the menu. In the menu, moves to the next item.",
    },
    KeyDoc {
        keys: &["↑"],
        action: "On the trigger, opens the menu. In the menu, moves to the previous item.",
    },
    KeyDoc {
        keys: &["Home"],
        action: "Moves to the first item.",
    },
    KeyDoc {
        keys: &["End"],
        action: "Moves to the last item.",
    },
    KeyDoc {
        keys: &["→"],
        action: "On a submenu trigger, opens the submenu and focuses its first item.",
    },
    KeyDoc {
        keys: &["←"],
        action: "In a submenu, closes it and returns to its trigger.",
    },
    KeyDoc {
        keys: &["A–Z"],
        action: "Moves to the next item starting with the typed letters.",
    },
    KeyDoc {
        keys: &["Escape"],
        action: "Closes the menu and its submenus, and returns focus to the trigger.",
    },
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Dropdown Menu",
            lead = "Displays a menu to the user, such as a set of actions or functions, triggered by a button.",
            trail = vec!["Components", "Menus"],
            crates = vec!["zgui-ui::dropdown_menu", "zgui-ui::menu"]
        ) {
            Example(files = sources!["examples/demo.rs"]) { DropdownMenuDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
                Prose(text = "The content is built from the shared menu parts, which also work in a context menu.")
                row(class = "doc-row") { PageLink(to = "menu") {"Menu Parts"} }
            }
            Section(title = "Examples") {
                Example(title = "Checkboxes", description = "`MenuCheckboxItem` with `close_on_select = false`, so the menu stays open.", files = sources!["examples/checkboxes.rs"]) {
                    DropdownMenuCheckboxes()
                }
                Example(title = "Radio group", description = "A `MenuRadioGroup` of `MenuRadioItem`s.", files = sources!["examples/radio.rs"]) {
                    DropdownMenuRadio()
                }
                Example(title = "Placement", description = "Below the trigger and start-aligned by default.", files = sources!["examples/placement.rs"]) {
                    DropdownMenuPlacement()
                }
                Example(title = "Controlled", description = "Open state in a signal, with `on_open_change`.", files = sources!["examples/controlled.rs"]) {
                    DropdownMenuControlled()
                }
                Example(title = "Row actions", description = "An icon-only trigger with an accessible name.", files = sources!["examples/row_actions.rs", "examples/row_actions.css"]) {
                    DropdownMenuRowActions()
                }
            }
            Section(title = "API reference") {
                PropsTable(props = ROOT, caption = "DropdownMenu")
                PropsTable(props = TRIGGER, caption = "DropdownMenuTrigger")
                PropsTable(props = CONTENT, caption = "DropdownMenuContent")
                row(class = "doc-row") { PageLink(to = "menu") {"Menu Parts API reference"} }
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
                Callout(kind = CalloutKind::Tip, title = "Shortcuts are not bound") {
                    Prose(text = "`shortcut` shows and announces a keystroke but does not bind it. Register the key on the window yourself.")
                }
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

view! {
    DropdownMenu {
        DropdownMenuTrigger(variant = ButtonVariant::Outline) {"Account"}
        DropdownMenuContent {
            MenuLabel {"Signed in as ada"}
            MenuSeparator()
            MenuItem(shortcut = "⌘,") {"Settings"}
            MenuItem {"Billing"}
            MenuSeparator()
            MenuItem(destructive = true) {"Sign out"}
        }
    }
}"#;
