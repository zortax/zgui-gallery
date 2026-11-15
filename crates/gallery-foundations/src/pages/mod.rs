//! The page registry of this crate.

mod accessibility;
mod icon_browser;
mod icons;
mod installation;
mod introduction;
mod layout;
mod motion;
mod reactivity;
mod styling;
mod theming;
mod tokens;
mod typography;

use gallery_kit::nav::{PageEntry, Section};

pub(crate) fn all() -> Vec<PageEntry> {
    vec![
        PageEntry {
            slug: "introduction",
            title: "Introduction",
            section: Section::GettingStarted,
            group: "",
            summary: "What zgui and zgui-ui are, and how to use this gallery.",
            keywords: &["start", "overview", "welcome"],
            badge: None,
            render: introduction::render,
        },
        PageEntry {
            slug: "installation",
            title: "Installation",
            section: Section::GettingStarted,
            group: "",
            summary: "Add zgui and zgui-ui to a project and open a first window.",
            keywords: &["setup", "cargo", "dependencies", "fonts"],
            badge: None,
            render: installation::render,
        },
        PageEntry {
            slug: "reactivity",
            title: "Reactivity & state",
            section: Section::GettingStarted,
            group: "",
            summary: "Signals, memos, stores, lists, context, effects, async work and Binding.",
            keywords: &["signal", "memo", "binding", "store", "state"],
            badge: None,
            render: reactivity::render,
        },
        PageEntry {
            slug: "styling",
            title: "Styling & variants",
            section: Section::GettingStarted,
            group: "",
            summary: "Sheets, scoped styles, variants, class toggles and forwarded attributes.",
            keywords: &["css", "style", "variants", "class"],
            badge: None,
            render: styling::render,
        },
        PageEntry {
            slug: "motion",
            title: "Motion & presence",
            section: Section::GettingStarted,
            group: "",
            summary: "Transitions, keyframes and exit animations with Presence.",
            keywords: &["animation", "transition", "keyframes", "presence"],
            badge: None,
            render: motion::render,
        },
        PageEntry {
            slug: "accessibility",
            title: "Accessibility & keyboard",
            section: Section::GettingStarted,
            group: "",
            summary: "Roles, labels, focus management and keyboard interaction.",
            keywords: &["a11y", "focus", "keyboard", "aria"],
            badge: None,
            render: accessibility::render,
        },
        PageEntry {
            slug: "theming",
            title: "Theming",
            section: Section::Foundations,
            group: "",
            summary: "Token themes, ThemeProvider, nested themes and component overrides.",
            keywords: &["theme", "tokens", "dark", "light"],
            badge: None,
            render: theming::render,
        },
        PageEntry {
            slug: "tokens",
            title: "Design tokens",
            section: Section::Foundations,
            group: "",
            summary: "Colour, space, radius, shadow, type and motion tokens.",
            keywords: &["color", "spacing", "radius", "shadow", "typography"],
            badge: None,
            render: tokens::render,
        },
        PageEntry {
            slug: "typography",
            title: "Typography",
            section: Section::Foundations,
            group: "",
            summary: "Fonts, the type scale, text wrapping and inline formatting.",
            keywords: &["font", "text", "type"],
            badge: None,
            render: typography::render,
        },
        PageEntry {
            slug: "icons",
            title: "Icons",
            section: Section::Foundations,
            group: "",
            summary: "The zgui-ui icon set and Lucide icons.",
            keywords: &["icon", "lucide", "svg"],
            badge: None,
            render: icons::render,
        },
        PageEntry {
            slug: "layout",
            title: "Layout",
            section: Section::Foundations,
            group: "",
            summary: "Flexbox, grid, sizing and scrolling with zgui elements.",
            keywords: &["flex", "grid", "layout", "scroll"],
            badge: None,
            render: layout::render,
        },
        PageEntry {
            slug: "tools/icons",
            title: "Icon Browser",
            section: Section::Tools,
            group: "",
            summary: "Search all Lucide icons and copy their constants.",
            keywords: &["lucide", "icons", "search"],
            badge: None,
            render: icon_browser::render,
        },
    ]
}
