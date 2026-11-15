//! The page registry of this crate.

mod alert;
mod aspect_ratio;
mod avatar;
mod badge;
mod button;
mod button_group;
mod card;
mod empty;
mod icon;
mod item;
mod kbd;
mod label;
mod progress;
mod separator;
mod skeleton;
mod spinner;
mod toggle;
mod toggle_group;

use gallery_kit::nav::{PageEntry, Section};

pub(crate) fn all() -> Vec<PageEntry> {
    vec![
        PageEntry {
            slug: "button",
            title: "Button",
            section: Section::Components,
            group: "Actions",
            summary: "Displays a button or a component that looks like a button.",
            keywords: &["click", "press", "action", "submit"],
            badge: None,
            render: button::render,
        },
        PageEntry {
            slug: "button-group",
            title: "Button Group",
            section: Section::Components,
            group: "Actions",
            summary: "Groups related buttons into one joined control.",
            keywords: &["group", "segmented", "toolbar"],
            badge: None,
            render: button_group::render,
        },
        PageEntry {
            slug: "toggle",
            title: "Toggle",
            section: Section::Components,
            group: "Actions",
            summary: "A two-state button that stays pressed.",
            keywords: &["pressed", "on", "off"],
            badge: None,
            render: toggle::render,
        },
        PageEntry {
            slug: "toggle-group",
            title: "Toggle Group",
            section: Section::Components,
            group: "Actions",
            summary: "A set of toggles with single or multiple selection.",
            keywords: &["segmented", "choice"],
            badge: None,
            render: toggle_group::render,
        },
        PageEntry {
            slug: "badge",
            title: "Badge",
            section: Section::Components,
            group: "Display",
            summary: "Displays a badge or a component that looks like a badge.",
            keywords: &["tag", "chip", "label", "status"],
            badge: None,
            render: badge::render,
        },
        PageEntry {
            slug: "avatar",
            title: "Avatar",
            section: Section::Components,
            group: "Display",
            summary: "An image or initials that represent a person.",
            keywords: &["user", "profile", "picture"],
            badge: None,
            render: avatar::render,
        },
        PageEntry {
            slug: "card",
            title: "Card",
            section: Section::Components,
            group: "Display",
            summary: "A container with a header, content and footer.",
            keywords: &["panel", "surface", "container"],
            badge: None,
            render: card::render,
        },
        PageEntry {
            slug: "alert",
            title: "Alert",
            section: Section::Components,
            group: "Feedback",
            summary: "Displays a callout for user attention.",
            keywords: &["callout", "notice", "warning"],
            badge: None,
            render: alert::render,
        },
        PageEntry {
            slug: "empty",
            title: "Empty",
            section: Section::Components,
            group: "Feedback",
            summary: "Displays an empty state.",
            keywords: &["empty state", "placeholder", "zero"],
            badge: None,
            render: empty::render,
        },
        PageEntry {
            slug: "item",
            title: "Item",
            section: Section::Components,
            group: "Display",
            summary: "A flexible list row with media, content and actions.",
            keywords: &["list", "row", "entry"],
            badge: None,
            render: item::render,
        },
        PageEntry {
            slug: "kbd",
            title: "Kbd",
            section: Section::Components,
            group: "Display",
            summary: "Displays a keyboard key or shortcut.",
            keywords: &["keyboard", "shortcut", "key"],
            badge: None,
            render: kbd::render,
        },
        PageEntry {
            slug: "label",
            title: "Label",
            section: Section::Components,
            group: "Forms",
            summary: "Renders an accessible label associated with a control.",
            keywords: &["caption", "form"],
            badge: None,
            render: label::render,
        },
        PageEntry {
            slug: "separator",
            title: "Separator",
            section: Section::Components,
            group: "Layout",
            summary: "Visually or semantically separates content.",
            keywords: &["divider", "hr", "rule"],
            badge: None,
            render: separator::render,
        },
        PageEntry {
            slug: "skeleton",
            title: "Skeleton",
            section: Section::Components,
            group: "Feedback",
            summary: "A placeholder shown while content loads.",
            keywords: &["loading", "placeholder", "shimmer"],
            badge: None,
            render: skeleton::render,
        },
        PageEntry {
            slug: "spinner",
            title: "Spinner",
            section: Section::Components,
            group: "Feedback",
            summary: "An indicator of ongoing work.",
            keywords: &["loading", "progress", "busy"],
            badge: None,
            render: spinner::render,
        },
        PageEntry {
            slug: "progress",
            title: "Progress",
            section: Section::Components,
            group: "Feedback",
            summary: "Displays how far a task has come.",
            keywords: &["loading", "bar", "percent"],
            badge: None,
            render: progress::render,
        },
        PageEntry {
            slug: "aspect-ratio",
            title: "Aspect Ratio",
            section: Section::Components,
            group: "Layout",
            summary: "Displays content within a desired ratio.",
            keywords: &["ratio", "image", "video"],
            badge: None,
            render: aspect_ratio::render,
        },
        PageEntry {
            slug: "icon",
            title: "Icon",
            section: Section::Components,
            group: "Display",
            summary: "The zgui-ui icon component and its sizes.",
            keywords: &["svg", "glyph"],
            badge: None,
            render: icon::render,
        },
    ]
}
