use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::{Align, Placement, Side};

#[component]
pub fn SidebarDemo() -> impl IntoView {
    install_stylesheet("example-sidebar-demo", include_str!("demo.css"));

    view! {
        box(class = "sidebar-demo") {
            // Ctrl+B folds the panel; `shortcut = false` leaves the key to another provider.
            SidebarProvider(shortcut = false) {
                Sidebar(label = "Workspace") {
                    SidebarHeader { TeamSwitcher() }
                    SidebarContent {
                        NavMain()
                        NavProjects()
                    }
                    SidebarFooter { NavUser() }
                    SidebarRail()
                }
                SidebarInset {
                    row(class = "sidebar-demo__header") {
                        SidebarTrigger()
                        Separator(
                            orientation = SeparatorOrientation::Vertical,
                            class = "sidebar-demo__separator"
                        )
                        Breadcrumb {
                            BreadcrumbList {
                                BreadcrumbItem { BreadcrumbLink {"Building your application"} }
                                BreadcrumbSeparator()
                                BreadcrumbItem { BreadcrumbPage {"Data fetching"} }
                            }
                        }
                    }
                    column(class = "sidebar-demo__body") {
                        box(class = "sidebar-demo__tiles") {
                            box(class = "sidebar-demo__tile")
                            box(class = "sidebar-demo__tile")
                            box(class = "sidebar-demo__tile")
                        }
                        box(class = "sidebar-demo__panel")
                    }
                }
            }
        }
    }
}

#[component]
fn TeamSwitcher() -> impl IntoView {
    view! {
        SidebarMenu {
            SidebarMenuItem {
                SidebarMenuButton(size = SidebarMenuSize::Lg, tooltip = "Acme Inc") {
                    row(class = "sidebar-demo__logo") {
                        Lucide(icon = lucide::GALLERY_VERTICAL_END)
                    }
                    column(class = "sidebar-demo__two-lines") {
                        text(class = "sidebar-demo__strong") {"Acme Inc"}
                        text(class = "sidebar-demo__small") {"Enterprise"}
                    }
                    Lucide(icon = lucide::CHEVRONS_UP_DOWN)
                }
            }
        }
    }
}

#[component]
fn NavMain() -> impl IntoView {
    // Each top-level entry folds its sub-menu; Playground starts open.
    let playground = RwSignal::new_local(true);
    let models = RwSignal::new_local(false);

    view! {
        SidebarGroup {
            SidebarGroupLabel {"Platform"}
            SidebarMenu {
                SidebarMenuItem {
                    Collapsible(open = playground) {
                        SidebarMenuButton(
                            active = true,
                            tooltip = "Playground",
                            a11y:expanded = move || playground.get(),
                            on:click = move |_| playground.update(|open| *open = !*open)
                        ) {
                            Lucide(icon = lucide::SQUARE_TERMINAL)
                            text(class = "zui-sidebar__menu-label") {"Playground"}
                            Lucide(
                                icon = lucide::CHEVRON_RIGHT,
                                class = "sidebar-demo__chevron",
                                attr:data-open = move || playground.get().then(|| "true".into())
                            )
                        }
                        CollapsibleContent {
                            SidebarMenuSub {
                                SidebarMenuSubItem { SidebarMenuSubButton {"History"} }
                                SidebarMenuSubItem {
                                    SidebarMenuSubButton(active = true) {"Starred"}
                                }
                                SidebarMenuSubItem { SidebarMenuSubButton {"Settings"} }
                            }
                        }
                    }
                }
                SidebarMenuItem {
                    Collapsible(open = models) {
                        SidebarMenuButton(
                            tooltip = "Models",
                            a11y:expanded = move || models.get(),
                            on:click = move |_| models.update(|open| *open = !*open)
                        ) {
                            Lucide(icon = lucide::BOT)
                            text(class = "zui-sidebar__menu-label") {"Models"}
                            Lucide(
                                icon = lucide::CHEVRON_RIGHT,
                                class = "sidebar-demo__chevron",
                                attr:data-open = move || models.get().then(|| "true".into())
                            )
                        }
                        CollapsibleContent {
                            SidebarMenuSub {
                                SidebarMenuSubItem { SidebarMenuSubButton {"Genesis"} }
                                SidebarMenuSubItem { SidebarMenuSubButton {"Explorer"} }
                                SidebarMenuSubItem { SidebarMenuSubButton {"Quantum"} }
                            }
                        }
                    }
                }
                SidebarMenuItem {
                    SidebarMenuButton(tooltip = "Documentation") {
                        Lucide(icon = lucide::BOOK_OPEN)
                        "Documentation"
                    }
                }
                SidebarMenuItem {
                    SidebarMenuButton(tooltip = "Settings") {
                        Lucide(icon = lucide::SETTINGS_2)
                        "Settings"
                    }
                }
            }
        }
    }
}

#[component]
fn NavProjects() -> impl IntoView {
    view! {
        SidebarGroup {
            SidebarGroupLabel {"Projects"}
            SidebarGroupAction(label = "Add project") { Lucide(icon = lucide::PLUS) }
            SidebarMenu {
                Project(name = "Design Engineering", icon = lucide::FRAME)
                Project(name = "Sales & Marketing", icon = lucide::CHART_PIE)
                Project(name = "Travel", icon = lucide::MAP)
            }
        }
    }
}

#[component]
fn Project(name: &'static str, icon: &'static str) -> impl IntoView {
    view! {
        SidebarMenuItem {
            SidebarMenuButton(tooltip = name) {
                Lucide(icon = icon)
                text(class = "zui-sidebar__menu-label") {{name}}
            }
            SidebarMenuAction(label = "More", hover_only = true) {
                Lucide(icon = lucide::ELLIPSIS)
            }
        }
    }
}

#[component]
fn NavUser() -> impl IntoView {
    view! {
        DropdownMenu {
            DropdownMenuTrigger(variant = ButtonVariant::Ghost, class = "sidebar-demo__user") {
                Avatar(size = AvatarSize::Sm, label = "Shadcn") {"CN"}
                column(class = "sidebar-demo__two-lines") {
                    text(class = "sidebar-demo__strong") {"shadcn"}
                    text(class = "sidebar-demo__small") {"m@example.com"}
                }
                Lucide(icon = lucide::CHEVRONS_UP_DOWN)
            }
            DropdownMenuContent(placement = Placement::new(Side::Right, Align::End)) {
                MenuLabel {"m@example.com"}
                MenuSeparator()
                MenuItem { Lucide(icon = lucide::SPARKLES) "Upgrade to Pro" }
                MenuSeparator()
                MenuItem { Lucide(icon = lucide::BADGE_CHECK) "Account" }
                MenuItem { Lucide(icon = lucide::CREDIT_CARD) "Billing" }
                MenuItem { Lucide(icon = lucide::BELL) "Notifications" }
                MenuSeparator()
                MenuItem { Lucide(icon = lucide::LOG_OUT) "Log out" }
            }
        }
    }
}
