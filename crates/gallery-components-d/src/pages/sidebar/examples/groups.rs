use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn SidebarGroups() -> impl IntoView {
    install_stylesheet("example-sidebar-groups", include_str!("groups.css"));
    let added = RwSignal::new_local(0_u32);

    view! {
        box(class = "sidebar-groups") {
            SidebarProvider(shortcut = false) {
                Sidebar(label = "Workspace") {
                    SidebarContent {
                        SidebarGroup {
                            SidebarGroupLabel {"Inbox"}
                            SidebarGroupContent {
                                SidebarMenu {
                                    SidebarMenuItem {
                                        SidebarMenuButton(active = true) {
                                            Lucide(icon = lucide::INBOX)
                                            "All mail"
                                        }
                                        SidebarMenuBadge {"128"}
                                    }
                                    SidebarMenuItem {
                                        SidebarMenuButton {
                                            Lucide(icon = lucide::STAR)
                                            "Starred"
                                        }
                                        SidebarMenuBadge {"9"}
                                    }
                                    SidebarMenuItem {
                                        SidebarMenuButton {
                                            Lucide(icon = lucide::SEND)
                                            "Sent"
                                        }
                                    }
                                }
                            }
                        }
                        SidebarSeparator()
                        SidebarGroup {
                            SidebarGroupLabel {"Projects"}
                            // A control in the corner of the group's label row.
                            SidebarGroupAction(
                                label = "Add project",
                                on:click = move |_| added.update(|n| *n += 1)
                            ) {
                                Lucide(icon = lucide::PLUS)
                            }
                            SidebarGroupContent {
                                SidebarMenu {
                                    Project(name = "Website redesign", chart = 1)
                                    Project(name = "Mobile app", chart = 2)
                                    Project(name = "Q3 campaign", chart = 3)
                                }
                            }
                        }
                        SidebarGroup {
                            SidebarGroupLabel {"Sizes and variants"}
                            SidebarGroupContent {
                                SidebarMenu {
                                    SidebarMenuItem {
                                        SidebarMenuButton(size = SidebarMenuSize::Sm) {
                                            Lucide(icon = lucide::LIFE_BUOY)
                                            "Small"
                                        }
                                    }
                                    SidebarMenuItem {
                                        SidebarMenuButton(variant = SidebarMenuVariant::Outline) {
                                            Lucide(icon = lucide::MESSAGE_SQUARE)
                                            "Outline"
                                        }
                                    }
                                    SidebarMenuItem {
                                        SidebarMenuButton(disabled = true) {
                                            Lucide(icon = lucide::LOCK)
                                            "Disabled"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                SidebarInset {
                    text(class = "sidebar-groups__page") {{move || {
                        format!("Add project pressed {} times.", added.get())
                    }}}
                }
            }
        }
    }
}

#[component]
fn Project(name: &'static str, chart: u8) -> impl IntoView {
    view! {
        SidebarMenuItem {
            SidebarMenuButton {
                box(
                    class = "sidebar-groups__dot",
                    style:background-color = move || Some(format!("var(--zui-color-chart-{chart})"))
                )
                text {{name}}
            }
            // SidebarMenuAction is a plain control, so a menu uses its own trigger in that spot.
            DropdownMenu {
                DropdownMenuTrigger(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::IconXs,
                    class = "sidebar-groups__more",
                    a11y:label = format!("{name} actions")
                ) {
                    Lucide(icon = lucide::ELLIPSIS)
                }
                DropdownMenuContent {
                    MenuItem { Lucide(icon = lucide::FOLDER_OPEN) "Open project" }
                    MenuItem { Lucide(icon = lucide::SHARE) "Share" }
                    MenuSeparator()
                    MenuItem(destructive = true) { Lucide(icon = lucide::TRASH_2) "Delete" }
                }
            }
        }
    }
}
