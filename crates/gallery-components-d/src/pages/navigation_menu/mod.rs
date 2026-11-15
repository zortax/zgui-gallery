//! The Navigation Menu page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::active::NavigationMenuActiveProps;
use examples::controlled::NavigationMenuControlledProps;
use examples::demo::NavigationMenuDemoProps;
use examples::indicator::NavigationMenuWithIndicatorProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const MENU: &[PropDoc] = &[
    prop!(
        "value",
        "Binding<String>",
        "—",
        "Controlled open section. An empty string means none."
    ),
    prop!(
        "default_value",
        "String",
        "\"\"",
        "Initially open section, when uncontrolled."
    ),
    prop!(
        "on_change",
        "UnsyncCallback<String>",
        "None",
        "Called with the open section (or \"\") when it changes."
    ),
    prop!(
        "label",
        "String",
        "\"Main\"",
        "The accessible name of the navigation region."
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
        "Classes merged after the menu's own. The root sets data-state=\"open\" while any panel is open."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
    prop!("children", "Children", "—", "One NavigationMenuList."),
];

const LIST: &[PropDoc] = &[
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the bar's own."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
    prop!(
        "children",
        "Children",
        "—",
        "NavigationMenuItems. The bar is a single tab stop; ← and → move between items."
    ),
];

const ITEM: &[PropDoc] = &[
    prop!(
        "value",
        "String",
        "—",
        "Identifies the section in value. Required."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the section's own."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
    prop!(
        "children",
        "Children",
        "—",
        "A trigger and its content (plus an optional indicator), or a single link."
    ),
];

const TRIGGER: &[PropDoc] = &[
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the trigger's own. The trigger sets data-state."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes and listeners."),
    prop!(
        "children",
        "Children",
        "—",
        "The label. A chevron after it rotates while open."
    ),
];

const CONTENT: &[PropDoc] = &[
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the panel's own."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
    prop!(
        "children",
        "ChildrenFn",
        "—",
        "The panel, built each time it opens. Rendered in an overlay below its trigger."
    ),
];

const LINK: &[PropDoc] = &[
    prop!(
        "active",
        "Signal<bool>",
        "false",
        "Marks the current page's link. Sets data-active=\"true\" and announces it as current."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the link's own."
    ),
    prop!(
        "attrs",
        "Attrs",
        "—",
        "Forwarded attributes and listeners. Navigate in on:click."
    ),
    prop!(
        "children",
        "Children",
        "—",
        "The label, or a title and description. Inside a panel, children are laid out in a column."
    ),
];

const INDICATOR: &[PropDoc] = &[
    prop!("class", "Classes", "—", "Classes merged after its own."),
    prop!(
        "attrs",
        "Attrs",
        "—",
        "Forwarded attributes. Hidden from assistive technology."
    ),
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["Tab"],
        action: "Moves focus into the bar, then into an open panel's links.",
    },
    KeyDoc {
        keys: &["←", "→"],
        action: "Moves between the sections of the bar.",
    },
    KeyDoc {
        keys: &["Enter", "Space"],
        action: "Opens or closes the focused section, or follows a link.",
    },
    KeyDoc {
        keys: &["Esc"],
        action: "Closes the open panel and returns focus to its trigger.",
    },
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Navigation Menu",
            lead = "A collection of links for navigating websites.",
            trail = vec!["Components", "Navigation"],
            crates = vec!["zgui-ui::navigation_menu"]
        ) {
            Example(files = sources!["examples/demo.rs", "examples/demo.css"]) { NavigationMenuDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
            }
            Section(title = "Examples") {
                Example(
                    title = "Active link",
                    description = "Top-level links are items without a trigger. active marks the current page.",
                    files = sources!["examples/active.rs", "examples/active.css"]
                ) { NavigationMenuActive() }
                Example(
                    title = "Controlled",
                    description = "An RwSignal<String> as value opens and closes sections from outside.",
                    files = sources!["examples/controlled.rs", "examples/controlled.css"]
                ) { NavigationMenuControlled() }
                Example(
                    title = "Indicator",
                    description = "NavigationMenuIndicator draws an arrow from the trigger to its open panel.",
                    files = sources!["examples/indicator.rs"],
                    min_height = "300px"
                ) { NavigationMenuWithIndicator() }
            }
            Section(title = "API reference") {
                PropsTable(props = MENU, caption = "NavigationMenu")
                PropsTable(props = LIST, caption = "NavigationMenuList")
                PropsTable(props = ITEM, caption = "NavigationMenuItem")
                PropsTable(props = TRIGGER, caption = "NavigationMenuTrigger")
                PropsTable(props = CONTENT, caption = "NavigationMenuContent")
                PropsTable(props = LINK, caption = "NavigationMenuLink")
                PropsTable(props = INDICATOR, caption = "NavigationMenuIndicator")
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
                Callout(kind = CalloutKind::Note, title = "Not a menubar") {
                    Prose(text = "A navigation menu is a `Navigation` region with a list of links, and its triggers are disclosure buttons. For application commands, use `Menubar`.")
                }
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

view! {
    NavigationMenu(label = "Main") {
        NavigationMenuList {
            NavigationMenuItem(value = "products") {
                NavigationMenuTrigger {"Products"}
                NavigationMenuContent {
                    NavigationMenuLink {"Editor"}
                    NavigationMenuLink {"Runtime"}
                }
            }
            NavigationMenuItem(value = "pricing") {
                NavigationMenuLink {"Pricing"}
            }
        }
    }
}"#;
