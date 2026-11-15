//! The App Shell & Navbar block.

mod block;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use block::shell::AppShellBlockProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "App Shell & Navbar",
            lead = "A top bar with a mega menu, search, notifications and an account menu, section \
                tabs, a collapsible sidebar and a breadcrumb.",
            trail = vec!["Blocks", "Application"],
            wide = true
        ) {
            Example(
                files = sources![
                    "block/shell.rs",
                    "block/main_nav.rs",
                    "block/search.rs",
                    "block/notifications.rs",
                    "block/account_menu.rs",
                    "block/app_sidebar.rs",
                    "block/page.rs",
                    "block/data.rs",
                    "block/block.css",
                ],
                center = false,
                padded = false,
                height = "720px"
            ) {
                AppShellBlock()
            }
            Section(title = "Built with") {
                row(class = "doc-row") {
                    PageLink(to = "navigation-menu") {"Navigation Menu"}
                    PageLink(to = "command") {"Command"}
                    PageLink(to = "popover") {"Popover"}
                    PageLink(to = "dropdown-menu") {"Dropdown Menu"}
                    PageLink(to = "tabs") {"Tabs"}
                    PageLink(to = "sidebar") {"Sidebar"}
                    PageLink(to = "breadcrumb") {"Breadcrumb"}
                    PageLink(to = "avatar") {"Avatar"}
                }
                Prose(text = "The `SidebarProvider` sets `shortcut = false`, so the block's \
                    sidebar doesn't take Ctrl+B from the app around it.")
            }
        }
    }
}
