use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn BreadcrumbCustomSeparator() -> impl IntoView {
    view! {
        column(class = "doc-stack") {
            Breadcrumb {
                BreadcrumbList {
                    BreadcrumbItem { BreadcrumbLink {"Home"} }
                    BreadcrumbSeparator { Lucide(icon = lucide::SLASH) }
                    BreadcrumbItem { BreadcrumbLink {"Components"} }
                    BreadcrumbSeparator { Lucide(icon = lucide::SLASH) }
                    BreadcrumbItem { BreadcrumbPage {"Breadcrumb"} }
                }
            }
            Breadcrumb {
                BreadcrumbList {
                    BreadcrumbItem { BreadcrumbLink {"Store"} }
                    BreadcrumbSeparator { Lucide(icon = lucide::DOT) }
                    BreadcrumbItem { BreadcrumbLink {"Audio"} }
                    BreadcrumbSeparator { Lucide(icon = lucide::DOT) }
                    BreadcrumbItem { BreadcrumbPage {"Headphones"} }
                }
            }
            Breadcrumb {
                BreadcrumbList {
                    BreadcrumbItem { BreadcrumbLink {"acme"} }
                    BreadcrumbSeparator {"/"}
                    BreadcrumbItem { BreadcrumbLink {"web"} }
                    BreadcrumbSeparator {"/"}
                    BreadcrumbItem { BreadcrumbPage {"main"} }
                }
            }
        }
    }
}
