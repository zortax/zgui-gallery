//! The page registry of this crate.

mod alert_dialog;
mod command;
mod context_menu;
mod dialog;
mod drawer;
mod dropdown_menu;
mod hover_card;
mod menu;
mod menubar;
mod popover;
mod sheet;
mod toast;
mod tooltip;

use gallery_kit::nav::{PageEntry, Section};

pub(crate) fn all() -> Vec<PageEntry> {
    vec![
        PageEntry {
            slug: "dialog",
            title: "Dialog",
            section: Section::Components,
            group: "Overlays",
            summary: "A window overlaid on the page that renders the content underneath inert.",
            keywords: &["modal", "popup", "window"],
            badge: None,
            render: dialog::render,
        },
        PageEntry {
            slug: "alert-dialog",
            title: "Alert Dialog",
            section: Section::Components,
            group: "Overlays",
            summary: "A modal that interrupts with important content and expects a response.",
            keywords: &["confirm", "modal"],
            badge: None,
            render: alert_dialog::render,
        },
        PageEntry {
            slug: "sheet",
            title: "Sheet",
            section: Section::Components,
            group: "Overlays",
            summary: "A panel that slides in from an edge of the screen.",
            keywords: &["drawer", "side panel"],
            badge: None,
            render: sheet::render,
        },
        PageEntry {
            slug: "drawer",
            title: "Drawer",
            section: Section::Components,
            group: "Overlays",
            summary: "A panel that slides up from the bottom with a handle.",
            keywords: &["bottom sheet"],
            badge: None,
            render: drawer::render,
        },
        PageEntry {
            slug: "popover",
            title: "Popover",
            section: Section::Components,
            group: "Overlays",
            summary: "Rich content in a portal, anchored to a trigger.",
            keywords: &["popup", "flyout"],
            badge: None,
            render: popover::render,
        },
        PageEntry {
            slug: "tooltip",
            title: "Tooltip",
            section: Section::Components,
            group: "Overlays",
            summary: "A label that appears on hover or focus.",
            keywords: &["hint", "title"],
            badge: None,
            render: tooltip::render,
        },
        PageEntry {
            slug: "hover-card",
            title: "Hover Card",
            section: Section::Components,
            group: "Overlays",
            summary: "Previews the content behind a link.",
            keywords: &["preview", "profile"],
            badge: None,
            render: hover_card::render,
        },
        PageEntry {
            slug: "toast",
            title: "Toast",
            section: Section::Components,
            group: "Feedback",
            summary: "A short message that disappears on its own.",
            keywords: &["notification", "sonner", "snackbar"],
            badge: None,
            render: toast::render,
        },
        PageEntry {
            slug: "dropdown-menu",
            title: "Dropdown Menu",
            section: Section::Components,
            group: "Menus",
            summary: "A menu of actions opened by a button.",
            keywords: &["menu", "actions"],
            badge: None,
            render: dropdown_menu::render,
        },
        PageEntry {
            slug: "context-menu",
            title: "Context Menu",
            section: Section::Components,
            group: "Menus",
            summary: "A menu opened by a right-click on an area.",
            keywords: &["right click", "menu"],
            badge: None,
            render: context_menu::render,
        },
        PageEntry {
            slug: "menu",
            title: "Menu Parts",
            section: Section::Components,
            group: "Menus",
            summary: "Items, groups, separators and submenus shared by all menus.",
            keywords: &["menu item", "submenu"],
            badge: None,
            render: menu::render,
        },
        PageEntry {
            slug: "menubar",
            title: "Menubar",
            section: Section::Components,
            group: "Menus",
            summary: "A desktop-style bar of menus.",
            keywords: &["menu", "application"],
            badge: None,
            render: menubar::render,
        },
        PageEntry {
            slug: "command",
            title: "Command",
            section: Section::Components,
            group: "Menus",
            summary: "A searchable list of commands, inline or in a dialog.",
            keywords: &["palette", "cmdk", "search"],
            badge: None,
            render: command::render,
        },
    ]
}
