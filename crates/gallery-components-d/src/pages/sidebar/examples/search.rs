use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const COMPONENTS: [&str; 12] = [
    "Accordion",
    "Alert",
    "Avatar",
    "Badge",
    "Button",
    "Calendar",
    "Card",
    "Checkbox",
    "Dialog",
    "Popover",
    "Select",
    "Tabs",
];

#[component]
pub fn SidebarSearch() -> impl IntoView {
    install_stylesheet("example-sidebar-search", include_str!("search.css"));
    let query = RwSignal::new_local(String::new());
    let matches = move || {
        let query = query.get().to_lowercase();
        COMPONENTS
            .into_iter()
            .filter(|name| name.to_lowercase().contains(&query))
            .collect::<Vec<_>>()
    };

    view! {
        box(class = "sidebar-search") {
            SidebarProvider(shortcut = false) {
                Sidebar(label = "Components") {
                    SidebarHeader {
                        SidebarInput(
                            value = query,
                            placeholder = "Search components…",
                            a11y:label = "Search components"
                        )
                    }
                    SidebarContent {
                        SidebarGroup {
                            SidebarGroupLabel {{move || format!("{} components", matches().len())}}
                            SidebarMenu {
                                for name in move || matches(), key = |name: &&str| *name {
                                    SidebarMenuItem {
                                        SidebarMenuButton {
                                            Lucide(icon = lucide::COMPONENT)
                                            text {{name}}
                                        }
                                    }
                                }
                                if move || matches().is_empty() {
                                    text(class = "sidebar-search__empty") {"No results."}
                                } else {}
                            }
                        }
                    }
                }
                SidebarInset {
                    text(class = "sidebar-search__page") {"Pick a component to read about it."}
                }
            }
        }
    }
}
