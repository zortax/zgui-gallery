use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const SIBLINGS: [&str; 4] = ["Breadcrumb", "Navigation Menu", "Pagination", "Sidebar"];

#[component]
pub fn BreadcrumbDropdown() -> impl IntoView {
    let current = RwSignal::new_local("Breadcrumb");

    view! {
        Breadcrumb {
            BreadcrumbList {
                BreadcrumbItem { BreadcrumbLink {"Docs"} }
                BreadcrumbSeparator()
                BreadcrumbItem { BreadcrumbLink {"Components"} }
                BreadcrumbSeparator()
                BreadcrumbItem {
                    // The last crumb switches between siblings.
                    DropdownMenu {
                        DropdownMenuTrigger(variant = ButtonVariant::Ghost, size = ButtonSize::Sm) {
                            text {{move || current.get()}}
                            Lucide(icon = lucide::CHEVRON_DOWN)
                        }
                        DropdownMenuContent {
                            MenuLabel {"Navigation"}
                            Siblings(current = current)
                        }
                    }
                }
            }
        }
    }
}

/// Built inside the menu content, which is rebuilt each time the menu opens.
#[component]
fn Siblings(current: RwSignal<&'static str, zgui::reactive::LocalStorage>) -> impl IntoView {
    SIBLINGS
        .into_iter()
        .map(|name| {
            view! {
                MenuItem(on_select = UnsyncCallback::new(move |()| current.set(name))) {{name}}
            }
            .into_view()
        })
        .collect::<Vec<_>>()
}
