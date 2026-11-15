//! The page registry of this crate.

mod accordion;
mod breadcrumb;
mod carousel;
mod chart;
mod collapsible;
mod data_table;
mod navigation_menu;
mod pagination;
mod resizable;
mod scroll_area;
mod settings;
mod sidebar;
mod table;
mod tabs;
mod virtual_list;

use gallery_kit::nav::{PageEntry, Section};

pub(crate) fn all() -> Vec<PageEntry> {
    vec![
        PageEntry {
            slug: "accordion",
            title: "Accordion",
            section: Section::Components,
            group: "Disclosure",
            summary: "Vertically stacked headings that each reveal a section.",
            keywords: &["collapse", "faq", "expand"],
            badge: None,
            render: accordion::render,
        },
        PageEntry {
            slug: "collapsible",
            title: "Collapsible",
            section: Section::Components,
            group: "Disclosure",
            summary: "A panel that expands and collapses.",
            keywords: &["expand", "toggle"],
            badge: None,
            render: collapsible::render,
        },
        PageEntry {
            slug: "tabs",
            title: "Tabs",
            section: Section::Components,
            group: "Disclosure",
            summary: "Layered sections shown one at a time.",
            keywords: &["tab", "panel"],
            badge: None,
            render: tabs::render,
        },
        PageEntry {
            slug: "breadcrumb",
            title: "Breadcrumb",
            section: Section::Components,
            group: "Navigation",
            summary: "The path to the current page.",
            keywords: &["trail", "path"],
            badge: None,
            render: breadcrumb::render,
        },
        PageEntry {
            slug: "pagination",
            title: "Pagination",
            section: Section::Components,
            group: "Navigation",
            summary: "Navigation between pages of results.",
            keywords: &["pages", "pager"],
            badge: None,
            render: pagination::render,
        },
        PageEntry {
            slug: "navigation-menu",
            title: "Navigation Menu",
            section: Section::Components,
            group: "Navigation",
            summary: "A site navigation bar with dropdown sections.",
            keywords: &["navbar", "mega menu"],
            badge: None,
            render: navigation_menu::render,
        },
        PageEntry {
            slug: "sidebar",
            title: "Sidebar",
            section: Section::Components,
            group: "Navigation",
            summary: "A composable, collapsible side panel.",
            keywords: &["nav", "drawer", "panel"],
            badge: None,
            render: sidebar::render,
        },
        PageEntry {
            slug: "settings",
            title: "Settings",
            section: Section::Components,
            group: "Navigation",
            summary: "A settings layout with page list, panes and items.",
            keywords: &["preferences", "options"],
            badge: None,
            render: settings::render,
        },
        PageEntry {
            slug: "scroll-area",
            title: "Scroll Area",
            section: Section::Components,
            group: "Layout",
            summary: "A scroll container with accessible scrollbars.",
            keywords: &["scroll", "overflow"],
            badge: None,
            render: scroll_area::render,
        },
        PageEntry {
            slug: "resizable",
            title: "Resizable",
            section: Section::Components,
            group: "Layout",
            summary: "Panels resizable by dragging.",
            keywords: &["split", "pane", "splitter"],
            badge: None,
            render: resizable::render,
        },
        PageEntry {
            slug: "carousel",
            title: "Carousel",
            section: Section::Components,
            group: "Display",
            summary: "Slides shown one at a time.",
            keywords: &["slider", "gallery", "slides"],
            badge: None,
            render: carousel::render,
        },
        PageEntry {
            slug: "table",
            title: "Table",
            section: Section::Components,
            group: "Data",
            summary: "A table for presentational data.",
            keywords: &["grid", "rows"],
            badge: None,
            render: table::render,
        },
        PageEntry {
            slug: "data-table",
            title: "Data Table",
            section: Section::Components,
            group: "Data",
            summary: "A model-driven table with sorting, filtering, selection and paging.",
            keywords: &["grid", "sort", "filter"],
            badge: None,
            render: data_table::render,
        },
        PageEntry {
            slug: "virtual-list",
            title: "Virtual List",
            section: Section::Components,
            group: "Data",
            summary: "A list that only builds the visible rows.",
            keywords: &["virtualize", "performance", "long list"],
            badge: None,
            render: virtual_list::render,
        },
        PageEntry {
            slug: "chart",
            title: "Chart",
            section: Section::Components,
            group: "Data",
            summary: "Bar, line and area charts with legends and tooltips.",
            keywords: &["graph", "plot", "visualization"],
            badge: None,
            render: chart::render,
        },
    ]
}
