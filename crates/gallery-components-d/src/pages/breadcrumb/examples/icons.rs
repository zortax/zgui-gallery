use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn BreadcrumbWithIcons() -> impl IntoView {
    install_stylesheet("example-breadcrumb-icons", include_str!("icons.css"));

    view! {
        Breadcrumb {
            BreadcrumbList {
                BreadcrumbItem {
                    BreadcrumbLink(a11y:label = "Home") { Lucide(icon = lucide::HOUSE) }
                }
                BreadcrumbSeparator()
                BreadcrumbItem {
                    BreadcrumbLink(class = "breadcrumb-icons__crumb") {
                        Lucide(icon = lucide::FOLDER)
                        "Projects"
                    }
                }
                BreadcrumbSeparator()
                BreadcrumbItem {
                    BreadcrumbLink(class = "breadcrumb-icons__crumb") {
                        Lucide(icon = lucide::FOLDER)
                        "Marketing site"
                    }
                }
                BreadcrumbSeparator()
                BreadcrumbItem {
                    BreadcrumbPage(class = "breadcrumb-icons__crumb") {
                        Lucide(icon = lucide::SETTINGS)
                        "Settings"
                    }
                }
            }
        }
    }
}
