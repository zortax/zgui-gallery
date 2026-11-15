//! The navigation panel: every page, grouped by section, with a filter.

use zgui::prelude::*;
use zgui::reactive::LocalStorage;
use zgui::{component, view};
use zgui_ui::prelude::*;

use gallery_kit::icons::{LucideProps, lucide};
use gallery_kit::nav::{PageEntry, Section, use_nav, use_pages};

/// The sidebar.
#[component]
pub(crate) fn NavSidebar() -> impl IntoView {
    let filter = RwSignal::new_local(String::new());

    view! {
        Sidebar(label = "Gallery navigation", class = "nav") {
            SidebarHeader {
                InputGroup(class = "nav__filter") {
                    InputGroupAddon {
                        Lucide(icon = lucide::SEARCH, size = zgui_ui_icons::IconSize::Sm)
                    }
                    InputGroupInput(
                        value = filter,
                        placeholder = "Filter pages…",
                        a11y:label = "Filter pages"
                    )
                    if move || !filter.with(String::is_empty) {
                        InputGroupAddon(align = InputGroupAddonAlign::InlineEnd) {
                            InputGroupButton(
                                size = InputGroupButtonSize::IconXs,
                                a11y:label = "Clear the filter",
                                on:click = move |_| filter.set(String::new())
                            ) {
                                Lucide(icon = lucide::X, size = zgui_ui_icons::IconSize::Sm)
                            }
                        }
                    } else {}
                }
            }
            SidebarContent {
                {Section::ALL
                    .iter()
                    .map(|section| view! { NavSection(section = *section, filter = filter) }.into_view())
                    .collect::<Vec<_>>()}
            }
            SidebarFooter {
                text(class = "nav__footer") {"zgui 0.1 · zgui-ui 0.1"}
            }
        }
    }
}

/// One section of the sidebar, with its pages grouped under sub-headings.
#[component]
fn NavSection(section: Section, filter: RwSignal<String, LocalStorage>) -> impl IntoView {
    let pages = use_pages();
    let all: Vec<PageEntry> = pages.in_section(section).collect();
    let visible = Signal::derive_local(move || {
        let query = filter.get();
        all.iter()
            .filter(|page| query.is_empty() || page.matches(&query))
            .copied()
            .collect::<Vec<_>>()
    });
    let groups = Signal::derive_local(move || visible.with(|pages| grouped(pages)));
    let shown = move || visible.with(|pages| !pages.is_empty());

    view! {
        if move || shown() {
            SidebarGroup {
                SidebarGroupLabel {{section.label()}}
                SidebarGroupContent {
                    for group in move || groups.get(), key = |group: &(&'static str, Vec<PageEntry>)| group.0 {
                        NavGroup(group = group)
                    }
                }
            }
        } else {}
    }
}

/// The pages of a section by group, in the order each group first appears.
fn grouped(pages: &[PageEntry]) -> Vec<(&'static str, Vec<PageEntry>)> {
    let mut groups: Vec<(&'static str, Vec<PageEntry>)> = Vec::new();
    for page in pages {
        match groups.iter_mut().find(|(name, _)| *name == page.group) {
            Some((_, members)) => members.push(*page),
            None => groups.push((page.group, vec![*page])),
        }
    }
    groups
}

/// The pages of one group, under its sub-heading when it has a name.
#[component]
fn NavGroup(group: (&'static str, Vec<PageEntry>)) -> impl IntoView {
    let (name, pages) = group;
    let heading = (!name.is_empty())
        .then(|| view! { box(class = "nav__group") { text {{name}} } }.into_view());

    view! {
        {heading}
        SidebarMenu {
            {pages
                .into_iter()
                .map(|page| view! { NavItem(page = page) }.into_view())
                .collect::<Vec<_>>()}
        }
    }
}

/// One page entry.
#[component]
fn NavItem(page: PageEntry) -> impl IntoView {
    let nav = use_nav();
    let active = Signal::derive_local(move || nav.current() == page.slug);
    let badge = page
        .badge
        .map(|badge| view! { SidebarMenuBadge {{badge}} }.into_view());

    view! {
        SidebarMenuItem {
            SidebarMenuButton(
                active = active,
                size = SidebarMenuSize::Sm,
                on:click = move |_| nav.navigate(page.slug)
            ) {
                text(class = "nav__title") {{page.title}}
            }
            {badge}
        }
    }
}
