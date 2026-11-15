use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn BreadcrumbDemo() -> impl IntoView {
    view! {
        Breadcrumb {
            BreadcrumbList {
                BreadcrumbItem {
                    BreadcrumbLink(on:click = move |_| ()) {"Home"}
                }
                BreadcrumbSeparator()
                BreadcrumbItem {
                    // The collapsed middle of a long trail, behind a menu.
                    DropdownMenu {
                        DropdownMenuTrigger(
                            variant = ButtonVariant::Ghost,
                            size = ButtonSize::IconSm,
                            a11y:label = "Show hidden pages"
                        ) {
                            BreadcrumbEllipsis()
                        }
                        DropdownMenuContent {
                            MenuItem {"Documentation"}
                            MenuItem {"Themes"}
                            MenuItem {"GitHub"}
                        }
                    }
                }
                BreadcrumbSeparator()
                BreadcrumbItem {
                    BreadcrumbLink(on:click = move |_| ()) {"Components"}
                }
                BreadcrumbSeparator()
                BreadcrumbItem { BreadcrumbPage {"Breadcrumb"} }
            }
        }
    }
}
