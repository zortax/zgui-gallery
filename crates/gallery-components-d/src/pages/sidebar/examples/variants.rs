use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn SidebarVariants() -> impl IntoView {
    install_stylesheet("example-sidebar-variants", include_str!("variants.css"));
    let chosen = RwSignal::new_local(vec!["inset".to_owned()]);
    // The variant is read once when the sidebar is built, so a change rebuilds the frame.
    let variant = move || match chosen.get().first().map(String::as_str) {
        Some("floating") => SidebarVariant::Floating,
        Some("sidebar") => SidebarVariant::Sidebar,
        _ => SidebarVariant::Inset,
    };

    view! {
        column(class = "sidebar-variants") {
            ToggleGroup(value = chosen, variant = ToggleVariant::Outline, label = "Variant") {
                ToggleGroupItem(value = "sidebar") {"Sidebar"}
                ToggleGroupItem(value = "floating") {"Floating"}
                ToggleGroupItem(value = "inset") {"Inset"}
            }
            {move || view! { Frame(variant = variant()) }}
        }
    }
}

#[component]
fn Frame(variant: SidebarVariant) -> impl IntoView {
    view! {
        box(class = "sidebar-variants__frame") {
            SidebarProvider(shortcut = false) {
                Sidebar(variant = variant, label = "Navigation") {
                    SidebarHeader { text(class = "sidebar-variants__brand") {"Acme Inc"} }
                    SidebarContent {
                        SidebarGroup {
                            SidebarGroupLabel {"Application"}
                            SidebarGroupContent {
                                SidebarMenu {
                                    SidebarMenuItem {
                                        SidebarMenuButton(active = true, tooltip = "Home") {
                                            Lucide(icon = lucide::HOUSE)
                                            "Home"
                                        }
                                    }
                                    SidebarMenuItem {
                                        SidebarMenuButton(tooltip = "Inbox") {
                                            Lucide(icon = lucide::INBOX)
                                            "Inbox"
                                        }
                                        SidebarMenuBadge {"24"}
                                    }
                                    SidebarMenuItem {
                                        SidebarMenuButton(tooltip = "Calendar") {
                                            Lucide(icon = lucide::CALENDAR)
                                            "Calendar"
                                        }
                                    }
                                    SidebarMenuItem {
                                        SidebarMenuButton(tooltip = "Settings") {
                                            Lucide(icon = lucide::SETTINGS)
                                            "Settings"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                SidebarInset {
                    column(class = "sidebar-variants__page") {
                        row(class = "doc-row") {
                            SidebarTrigger()
                            text(class = "sidebar-variants__title") {"Home"}
                        }
                        box(class = "sidebar-variants__placeholder")
                    }
                }
            }
        }
    }
}
