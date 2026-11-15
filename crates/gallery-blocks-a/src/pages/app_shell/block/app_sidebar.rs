use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::{PROJECTS, Project, SidebarLink, WORKSPACE};
use super::shell::Location;

/// The collapsible left panel: workspace pages, projects and a usage meter.
#[component]
pub fn AppSidebar() -> impl IntoView {
    view! {
        Sidebar(label = "Workspace", class = "appshell-sidebar") {
            SidebarContent {
                SidebarGroup {
                    SidebarGroupLabel {"Workspace"}
                    SidebarGroupContent {
                        SidebarMenu {
                            {WORKSPACE
                                .iter()
                                .map(|link| view! { WorkspaceLink(link = link) }.into_view())
                                .collect::<Vec<_>>()}
                        }
                    }
                }
                SidebarGroup {
                    SidebarGroupLabel {"Projects"}
                    SidebarGroupAction(label = "New project") {
                        Lucide(icon = lucide::PLUS, size = IconSize::Sm)
                    }
                    SidebarGroupContent {
                        SidebarMenu {
                            {PROJECTS
                                .iter()
                                .map(|project| view! { ProjectLink(project = project) }.into_view())
                                .collect::<Vec<_>>()}
                        }
                    }
                }
            }
            SidebarFooter(class = "appshell-sidebar__footer") {
                column(class = "appshell-usage") {
                    row(class = "appshell-usage__row") {
                        text(class = "appshell-usage__label") {"Build minutes"}
                        text(class = "appshell-usage__value") {"3,420 / 5,000"}
                    }
                    Progress(value = Some(68.4), label = "Build minutes used")
                }
            }
            SidebarRail()
        }
    }
}

#[component]
fn WorkspaceLink(link: &'static SidebarLink) -> impl IntoView {
    let location = Location::current();
    let active = Signal::derive_local(move || location.page.get() == link.id);
    let badge = link
        .badge
        .map(|count| view! { SidebarMenuBadge {{count}} }.into_view());

    view! {
        SidebarMenuItem {
            SidebarMenuButton(
                active = active,
                tooltip = link.label,
                on:click = move |_| location.page.set(link.id.to_owned())
            ) {
                Lucide(icon = link.icon)
                text {{link.label}}
            }
            {badge}
        }
    }
}

#[component]
fn ProjectLink(project: &'static Project) -> impl IntoView {
    let location = Location::current();
    let active = Signal::derive_local(move || {
        location.page.get() == "project" && location.project.get() == project.id
    });

    view! {
        SidebarMenuItem {
            SidebarMenuButton(
                active = active,
                tooltip = project.name,
                on:click = move |_| {
                    location.project.set(project.id.to_owned());
                    location.page.set("project".to_owned());
                }
            ) {
                box(class = "appshell-project-dot", attr:data-tone = project.tone)
                text {{project.name}}
            }
        }
    }
}
