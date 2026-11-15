//! The Sidebar page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::collapse::SidebarCollapseModesProps;
use examples::demo::SidebarDemoProps;
use examples::groups::SidebarGroupsProps;
use examples::right::SidebarRightProps;
use examples::search::SidebarSearchProps;
use examples::skeleton::SidebarSkeletonProps;
use examples::submenus::SidebarSubmenusProps;
use examples::variants::SidebarVariantsProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const PROVIDER: &[PropDoc] = &[
    prop!(
        "open",
        "Binding<bool>",
        "—",
        "Controlled open state. A writable signal is updated on change."
    ),
    prop!(
        "default_open",
        "bool",
        "true",
        "Initial open state, when uncontrolled."
    ),
    prop!(
        "on_open_change",
        "UnsyncCallback<bool>",
        "None",
        "Called when the panel opens or collapses."
    ),
    prop!(
        "side",
        "SidebarSide",
        "Left",
        "Left or Right. The Sidebar can override it."
    ),
    prop!(
        "collapse",
        "SidebarCollapse",
        "Icon",
        "Icon (collapses to icons), Offcanvas (hides completely) or None (cannot collapse)."
    ),
    prop!(
        "variant",
        "SidebarVariant",
        "Sidebar",
        "Sidebar (flush, bordered), Floating (a raised card) or Inset (the page becomes a card)."
    ),
    prop!(
        "shortcut",
        "bool",
        "true",
        "Enables Ctrl+B (Cmd+B on macOS) to toggle the panel."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the frame's own. Set --zui-sidebar-width and --zui-sidebar-width-icon here."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
    prop!(
        "children",
        "Children",
        "—",
        "A Sidebar and a SidebarInset, in either order."
    ),
];

const SIDEBAR: &[PropDoc] = &[
    prop!(
        "label",
        "String",
        "\"Sidebar\"",
        "The accessible name of the complementary region."
    ),
    prop!(
        "side",
        "Option<SidebarSide>",
        "None",
        "Overrides the provider's side."
    ),
    prop!(
        "collapsible",
        "Option<SidebarCollapse>",
        "None",
        "Overrides the provider's collapse mode."
    ),
    prop!(
        "variant",
        "Option<SidebarVariant>",
        "None",
        "Overrides the provider's variant."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the panel's own."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
    prop!(
        "children",
        "Option<Children>",
        "None",
        "SidebarHeader, SidebarContent, SidebarFooter and SidebarRail."
    ),
];

const BANDS: &[PropDoc] = &[
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the band's own."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
    prop!(
        "children",
        "Children",
        "—",
        "Header and footer are fixed and SidebarContent scrolls. Same props for SidebarHeader, SidebarContent, SidebarFooter, SidebarGroupContent, SidebarMenu, SidebarMenuItem, SidebarMenuSub, SidebarMenuSubItem, SidebarMenuBadge and SidebarInset."
    ),
];

const GROUP_ACTION: &[PropDoc] = &[
    prop!(
        "label",
        "Option<String>",
        "None",
        "The accessible name, needed for an icon-only action."
    ),
    prop!("disabled", "Signal<bool>", "false", "Disables the control."),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the control's own."
    ),
    prop!(
        "attrs",
        "Attrs",
        "—",
        "Forwarded attributes and listeners, for example on:click."
    ),
    prop!("children", "Children", "—", "Usually one icon."),
];

const MENU_BUTTON: &[PropDoc] = &[
    prop!(
        "active",
        "Signal<bool>",
        "false",
        "Marks the current page. Highlighted and announced as current."
    ),
    prop!("disabled", "Signal<bool>", "false", "Disables the entry."),
    prop!(
        "size",
        "SidebarMenuSize",
        "Default",
        "Sm, Default or Lg (for two-line entries such as a team switcher)."
    ),
    prop!(
        "variant",
        "SidebarMenuVariant",
        "Default",
        "Default or Outline."
    ),
    prop!(
        "tooltip",
        "Option<String>",
        "None",
        "Shown beside the entry when collapsed to icons. Also used as its accessible name."
    ),
    prop!(
        "label",
        "Option<String>",
        "None",
        "The accessible name, when the children do not say it."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the entry's own."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes and listeners."),
    prop!(
        "children",
        "Children",
        "—",
        "An icon and a label. Wrap the label in text(class = \"zui-sidebar__menu-label\") to truncate it."
    ),
];

const MENU_ACTION: &[PropDoc] = &[
    prop!("label", "Option<String>", "None", "The accessible name."),
    prop!("disabled", "Signal<bool>", "false", "Disables the control."),
    prop!(
        "hover_only",
        "bool",
        "false",
        "Hides the action until the entry is hovered or focused."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the control's own."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes and listeners."),
    prop!("children", "Children", "—", "Usually one icon."),
];

const SUB_BUTTON: &[PropDoc] = &[
    prop!("active", "Signal<bool>", "false", "Marks the current page."),
    prop!("disabled", "Signal<bool>", "false", "Disables the entry."),
    prop!("size", "SidebarSubSize", "Md", "Md or Sm."),
    prop!(
        "label",
        "Option<String>",
        "None",
        "The accessible name, when the children do not say it."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the entry's own."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes and listeners."),
    prop!("children", "Children", "—", "The label."),
];

const SKELETON: &[PropDoc] = &[
    prop!(
        "icon",
        "bool",
        "false",
        "Draws an icon-sized block before the bar."
    ),
    prop!(
        "width",
        "Option<u8>",
        "None",
        "The bar width in percent. Defaults to varying widths."
    ),
    prop!("class", "Classes", "—", "Classes merged after its own."),
    prop!(
        "attrs",
        "Attrs",
        "—",
        "Forwarded attributes. Announced as busy."
    ),
];

const INPUT: &[PropDoc] = &[
    prop!(
        "value",
        "Binding<String>",
        "—",
        "Controlled text."
    ),
    prop!(
        "default_value",
        "Option<String>",
        "None",
        "Initial text, when uncontrolled."
    ),
    prop!(
        "on_change",
        "UnsyncCallback<String>",
        "None",
        "Called with the text after every edit."
    ),
    prop!(
        "placeholder",
        "Option<String>",
        "None",
        "Shown while empty."
    ),
    prop!("disabled", "Signal<bool>", "false", "Disables the input."),
    prop!(
        "labelled_by",
        "Option<NodeRef>",
        "None",
        "A visible label element. Otherwise pass a11y:label."
    ),
    prop!(
        "node_ref",
        "Option<NodeRef>",
        "None",
        "Binds the input element."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the input's own."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
];

const TRIGGER: &[PropDoc] = &[
    prop!(
        "label",
        "String",
        "\"Toggle sidebar\"",
        "The accessible name. SidebarRail takes the same props."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the control's own."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["Ctrl+B"],
        action: "Toggles the panel (Cmd+B on macOS). Disable with shortcut = false.",
    },
    KeyDoc {
        keys: &["Tab"],
        action: "Moves through entries, actions and inputs.",
    },
    KeyDoc {
        keys: &["Enter", "Space"],
        action: "Activates the focused entry, action or trigger.",
    },
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Sidebar",
            lead = "A composable, themeable and collapsible sidebar component.",
            trail = vec!["Components", "Navigation"],
            crates = vec!["zgui-ui::sidebar"]
        ) {
            Example(files = sources!["examples/demo.rs", "examples/demo.css"]) { SidebarDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
                Prose(text = "`SidebarProvider` holds the open state and layout options. Inside it, a `Sidebar` contains a header, scrolling groups and menus, and a footer. `SidebarInset` contains the page.")
                Callout(kind = CalloutKind::Tip, title = "Width") {
                    Prose(text = "Set `--zui-sidebar-width` (256px) and `--zui-sidebar-width-icon` (48px) on the provider's class to resize everything at once.")
                }
            }
            Section(title = "Examples") {
                Example(
                    title = "Variants",
                    description = "The Sidebar, Floating and Inset variants.",
                    files = sources!["examples/variants.rs", "examples/variants.css"]
                ) { SidebarVariants() }
                Example(
                    title = "Collapse modes",
                    description = "Icon collapses to icons with tooltips, Offcanvas slides out of view, None stays open.",
                    files = sources!["examples/collapse.rs", "examples/collapse.css"]
                ) { SidebarCollapseModes() }
                Example(
                    title = "Right side",
                    description = "SidebarSide::Right with Offcanvas collapse, as an inspector panel.",
                    files = sources!["examples/right.rs", "examples/right.css"]
                ) { SidebarRight() }
                Example(
                    title = "Groups, badges and actions",
                    description = "Group labels and actions, badges, per-entry menus shown on hover, and Sm, Outline and disabled entries.",
                    files = sources!["examples/groups.rs", "examples/groups.css"]
                ) { SidebarGroups() }
                Example(
                    title = "Sub-menus",
                    description = "Entries that expand a SidebarMenuSub through a Collapsible.",
                    files = sources!["examples/submenus.rs", "examples/submenus.css"]
                ) { SidebarSubmenus() }
                Example(
                    title = "Loading skeleton",
                    description = "SidebarMenuSkeleton rows as placeholders while entries load.",
                    files = sources!["examples/skeleton.rs", "examples/skeleton.css"]
                ) { SidebarSkeleton() }
                Example(
                    title = "Search",
                    description = "A SidebarInput in the header filters the menu as you type.",
                    files = sources!["examples/search.rs", "examples/search.css"]
                ) { SidebarSearch() }
            }
            Section(title = "API reference") {
                PropsTable(props = PROVIDER, caption = "SidebarProvider")
                PropsTable(props = SIDEBAR, caption = "Sidebar")
                PropsTable(props = BANDS, caption = "SidebarHeader, SidebarContent, SidebarFooter and other containers")
                PropsTable(props = GROUP_ACTION, caption = "SidebarGroupAction")
                PropsTable(props = MENU_BUTTON, caption = "SidebarMenuButton")
                PropsTable(props = MENU_ACTION, caption = "SidebarMenuAction")
                PropsTable(props = SUB_BUTTON, caption = "SidebarMenuSubButton")
                PropsTable(props = SKELETON, caption = "SidebarMenuSkeleton")
                PropsTable(props = INPUT, caption = "SidebarInput")
                PropsTable(props = TRIGGER, caption = "SidebarTrigger and SidebarRail")
                Prose(text = "Inside the provider, `SidebarContext::current()` provides `is_open()`, `toggle()`, `set_open()`, `side()`, `collapse()`, `variant()` and `is_icon_only()`.")
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
                Callout(kind = CalloutKind::Warning, title = "One shortcut per window") {
                    Prose(text = "Ctrl+B is handled at the window root. If a window has several providers, or the app already uses Ctrl+B, pass `shortcut = false` to all but one.")
                }
                Callout(kind = CalloutKind::Note, title = "Accessibility") {
                    Prose(text = "The panel is a `Complementary` region named by `label` and hidden from assistive technology while off-canvas. The inset is `Main`. Groups are named by their label. Entries are links announced as current when `active`. The trigger and rail report `expanded` and control the panel.")
                }
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

view! {
    SidebarProvider {
        Sidebar(label = "Project") {
            SidebarHeader { text {"Acme Inc"} }
            SidebarContent {
                SidebarGroup {
                    SidebarGroupLabel {"Application"}
                    SidebarGroupContent {
                        SidebarMenu {
                            SidebarMenuItem {
                                SidebarMenuButton(active = true, tooltip = "Home") {"Home"}
                            }
                        }
                    }
                }
            }
            SidebarFooter { text {"Signed in"} }
            SidebarRail()
        }
        SidebarInset {
            SidebarTrigger()
            text {"The page"}
        }
    }
}"#;
