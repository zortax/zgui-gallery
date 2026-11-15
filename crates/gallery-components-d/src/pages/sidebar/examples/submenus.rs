use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::LocalStorage;
use zgui::{component, view};
use zgui_ui::prelude::*;

type Current = RwSignal<&'static str, LocalStorage>;

#[component]
pub fn SidebarSubmenus() -> impl IntoView {
    install_stylesheet("example-sidebar-submenus", include_str!("submenus.css"));
    let current: Current = RwSignal::new_local("Introduction");

    view! {
        box(class = "sidebar-submenus") {
            SidebarProvider(shortcut = false) {
                Sidebar(label = "Documentation") {
                    SidebarContent {
                        SidebarGroup {
                            SidebarGroupLabel {"Documentation"}
                            SidebarMenu {
                                Section(
                                    icon = lucide::ROCKET,
                                    title = "Getting started",
                                    pages = &["Introduction", "Installation", "Project structure"],
                                    open = true,
                                    current = current
                                )
                                Section(
                                    icon = lucide::BOOK_OPEN,
                                    title = "Guides",
                                    pages = &["Routing", "Data fetching", "Styling", "Testing"],
                                    open = false,
                                    current = current
                                )
                                Section(
                                    icon = lucide::CODE,
                                    title = "API reference",
                                    pages = &["Components", "Hooks", "Configuration"],
                                    open = false,
                                    current = current
                                )
                            }
                        }
                    }
                }
                SidebarInset {
                    text(class = "sidebar-submenus__page") {{move || current.get()}}
                }
            }
        }
    }
}

/// One entry that folds a sub-menu. The entry toggles a Collapsible, whose content slides.
#[component]
fn Section(
    icon: &'static str,
    title: &'static str,
    pages: &'static [&'static str],
    open: bool,
    current: Current,
) -> impl IntoView {
    let open = RwSignal::new_local(open);
    let pages = pages
        .iter()
        .map(|&page| {
            view! {
                SidebarMenuSubItem {
                    SidebarMenuSubButton(
                        active = Signal::derive_local(move || current.get() == page),
                        on:click = move |_| current.set(page)
                    ) {{page}}
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>();

    view! {
        SidebarMenuItem {
            Collapsible(open = open) {
                SidebarMenuButton(
                    tooltip = title,
                    a11y:expanded = move || open.get(),
                    on:click = move |_| open.update(|open| *open = !*open)
                ) {
                    Lucide(icon = icon)
                    text {{title}}
                    Lucide(
                        icon = lucide::CHEVRON_RIGHT,
                        class = "sidebar-submenus__chevron",
                        attr:data-open = move || open.get().then(|| "true".to_owned())
                    )
                }
                CollapsibleContent {
                    SidebarMenuSub {{pages}}
                }
            }
        }
    }
}
