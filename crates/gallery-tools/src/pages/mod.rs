//! The page registry of this crate.

mod kitchen_sink;
mod theme_builder;
mod theme_facts;
mod themes;

use gallery_kit::nav::{PageEntry, Section};

pub(crate) fn all() -> Vec<PageEntry> {
    vec![
        PageEntry {
            slug: "tools/themes",
            title: "Theme Gallery",
            section: Section::Tools,
            group: "",
            summary: "Every gallery theme side by side.",
            keywords: &["themes", "palette", "preview"],
            badge: None,
            render: themes::render,
        },
        PageEntry {
            slug: "tools/theme-builder",
            title: "Theme Builder",
            section: Section::Tools,
            group: "",
            summary: "Adjust colour, radius, density, shadows and motion, then export the CSS.",
            keywords: &["customize", "editor", "generator"],
            badge: None,
            render: theme_builder::render,
        },
        PageEntry {
            slug: "tools/kitchen-sink",
            title: "Kitchen Sink",
            section: Section::Tools,
            group: "",
            summary: "Many components on one page, for checking a theme at a glance.",
            keywords: &["overview", "all components", "preview"],
            badge: None,
            render: kitchen_sink::render,
        },
    ]
}
