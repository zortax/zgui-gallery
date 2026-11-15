use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::LocalStorage;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn SidebarCollapseModes() -> impl IntoView {
    install_stylesheet("example-sidebar-collapse", include_str!("collapse.css"));
    let chosen = RwSignal::new_local(vec!["icon".to_owned()]);
    // Whether the panel is open, held here so the switch and the trigger stay in step.
    let open = RwSignal::new_local(false);
    let switch = NodeRef::new();
    let mode = move || match chosen.get().first().map(String::as_str) {
        Some("offcanvas") => SidebarCollapse::Offcanvas,
        Some("none") => SidebarCollapse::None,
        _ => SidebarCollapse::Icon,
    };

    view! {
        column(class = "sidebar-collapse") {
            row(class = "sidebar-collapse__controls") {
                ToggleGroup(value = chosen, variant = ToggleVariant::Outline, label = "Collapse") {
                    ToggleGroupItem(value = "icon") {"Icon"}
                    ToggleGroupItem(value = "offcanvas") {"Offcanvas"}
                    ToggleGroupItem(value = "none") {"None"}
                }
                row(class = "sidebar-collapse__switch") {
                    Switch(checked = open, node_ref = switch, a11y:label = "Open")
                    Label(control = switch) {"Open"}
                }
            }
            {move || view! { Frame(collapse = mode(), open = open) }}
        }
    }
}

#[component]
fn Frame(collapse: SidebarCollapse, open: RwSignal<bool, LocalStorage>) -> impl IntoView {
    let note = match collapse {
        SidebarCollapse::Icon => "Folds to a strip of icons; hover one for its tooltip.",
        SidebarCollapse::Offcanvas => "Slides out of the frame entirely; the rail brings it back.",
        SidebarCollapse::None => "Always open: the trigger and Ctrl+B do nothing.",
    };

    view! {
        box(class = "sidebar-collapse__frame") {
            SidebarProvider(open = open, collapse = collapse, shortcut = false) {
                Sidebar(label = "Mail") {
                    SidebarContent {
                        SidebarGroup {
                            SidebarGroupLabel {"Mail"}
                            SidebarMenu {
                                Entry(icon = lucide::INBOX, name = "Inbox", active = true)
                                Entry(icon = lucide::SEND, name = "Sent", active = false)
                                Entry(icon = lucide::FILE, name = "Drafts", active = false)
                                Entry(icon = lucide::ARCHIVE, name = "Archive", active = false)
                                Entry(icon = lucide::TRASH_2, name = "Trash", active = false)
                            }
                        }
                    }
                    SidebarRail()
                }
                SidebarInset {
                    column(class = "sidebar-collapse__page") {
                        SidebarTrigger()
                        text(class = "sidebar-collapse__note") {{note}}
                    }
                }
            }
        }
    }
}

#[component]
fn Entry(icon: &'static str, name: &'static str, active: bool) -> impl IntoView {
    view! {
        SidebarMenuItem {
            SidebarMenuButton(active = active, tooltip = name) {
                Lucide(icon = icon)
                text {{name}}
            }
        }
    }
}
