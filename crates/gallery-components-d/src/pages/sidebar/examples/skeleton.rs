use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const PROJECTS: [(&str, &str); 5] = [
    ("Analytics", lucide::CHART_BAR),
    ("Billing", lucide::CREDIT_CARD),
    ("Customers", lucide::USERS),
    ("Messages", lucide::MESSAGE_SQUARE),
    ("Reports", lucide::FILE),
];

#[component]
pub fn SidebarSkeleton() -> impl IntoView {
    install_stylesheet("example-sidebar-skeleton", include_str!("skeleton.css"));
    let loading = RwSignal::new_local(true);
    let switch = NodeRef::new();

    view! {
        column(class = "sidebar-skeleton") {
            row(class = "sidebar-skeleton__switch") {
                Switch(checked = loading, node_ref = switch, a11y:label = "Loading")
                Label(control = switch) {"Loading"}
            }
            box(class = "sidebar-skeleton__frame") {
                SidebarProvider(shortcut = false) {
                    Sidebar(label = "Projects") {
                        SidebarContent {
                            SidebarGroup {
                                SidebarGroupLabel {"Projects"}
                                SidebarMenu {
                                    if move || loading.get() {
                                        // Placeholder rows while the list loads.
                                        {(0..5)
                                            .map(|_| view! {
                                                SidebarMenuItem { SidebarMenuSkeleton(icon = true) }
                                            }.into_view())
                                            .collect::<Vec<_>>()}
                                    } else {
                                        {PROJECTS
                                            .map(|(name, icon)| view! {
                                                SidebarMenuItem {
                                                    SidebarMenuButton {
                                                        Lucide(icon = icon)
                                                        text {{name}}
                                                    }
                                                }
                                            }.into_view())
                                            .into_iter()
                                            .collect::<Vec<_>>()}
                                    }
                                }
                            }
                        }
                    }
                    SidebarInset {
                        text(class = "sidebar-skeleton__page") {
                            "Turn loading off to see the projects."
                        }
                    }
                }
            }
        }
    }
}
