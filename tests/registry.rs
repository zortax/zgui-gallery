//! The page registry: every slug is unique, and every zgui-ui component family has a page.

use std::collections::HashSet;

use gallery_kit::nav::Section;

#[test]
fn slugs_are_unique() {
    let mut seen = HashSet::new();
    for page in zgui_gallery::pages() {
        assert!(seen.insert(page.slug), "{} is registered twice", page.slug);
    }
}

#[test]
fn every_component_family_has_a_page() {
    const FAMILIES: &[&str] = &[
        "accordion",
        "alert",
        "alert-dialog",
        "aspect-ratio",
        "avatar",
        "badge",
        "breadcrumb",
        "button",
        "button-group",
        "calendar",
        "card",
        "carousel",
        "chart",
        "checkbox",
        "collapsible",
        "combobox",
        "command",
        "context-menu",
        "data-table",
        "date-picker",
        "dialog",
        "drawer",
        "dropdown-menu",
        "empty",
        "field",
        "form",
        "hover-card",
        "icon",
        "input",
        "input-group",
        "input-otp",
        "item",
        "kbd",
        "label",
        "menu",
        "menubar",
        "native-select",
        "navigation-menu",
        "pagination",
        "popover",
        "progress",
        "radio-group",
        "resizable",
        "scroll-area",
        "select",
        "separator",
        "settings",
        "sheet",
        "sidebar",
        "skeleton",
        "slider",
        "spinner",
        "switch",
        "table",
        "tabs",
        "textarea",
        "toast",
        "toggle",
        "toggle-group",
        "tooltip",
        "virtual-list",
    ];
    let pages = zgui_gallery::pages();
    for family in FAMILIES {
        assert!(
            pages
                .iter()
                .any(|page| page.slug == *family && page.section == Section::Components),
            "no component page for {family}"
        );
    }
}
