use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::LocalStorage;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::account_menu::AccountMenuProps;
use super::app_sidebar::AppSidebarProps;
use super::data::SECTIONS;
use super::main_nav::MainNavProps;
use super::notifications::NotificationsProps;
use super::page::PageBodyProps;
use super::search::SearchProps;

const CSS: &str = include_str!("block.css");

/// Where the reader is: which project, which section and which sidebar page.
///
/// Provided once by the shell; the sidebar, the tabs, the breadcrumb and the search palette all
/// read and write the same three signals.
#[derive(Copy, Clone)]
pub struct Location {
    pub project: RwSignal<String, LocalStorage>,
    pub section: RwSignal<String, LocalStorage>,
    pub page: RwSignal<String, LocalStorage>,
}

impl Location {
    pub fn current() -> Self {
        use_local_context::<Self>().expect("the app shell provides a Location")
    }
}

/// An application frame: a top bar, a tab strip, a collapsible sidebar and the page.
#[component]
pub fn AppShellBlock() -> impl IntoView {
    install_stylesheet("block-app-shell", CSS);
    let location = Location {
        project: RwSignal::new_local("atlas".to_owned()),
        section: RwSignal::new_local("overview".to_owned()),
        page: RwSignal::new_local("project".to_owned()),
    };
    provide_local_context(location);

    view! {
        column(class = "appshell") {
            row(class = "appshell__topbar") {
                row(class = "appshell__brand") {
                    box(class = "appshell__logo") {
                        Lucide(icon = lucide::TRIANGLE, size = IconSize::Sm)
                    }
                    text(class = "appshell__wordmark") {"Acme"}
                }
                MainNav()
                spacer()
                Search()
                Notifications()
                AccountMenu()
            }
            Tabs(value = location.section, label = "Project sections", class = "appshell__tabs") {
                TabsList(variant = TabsListVariant::Line) {
                    {SECTIONS
                        .iter()
                        .map(|(id, label)| {
                            view! { TabsTrigger(value = *id) {{*label}} }.into_view()
                        })
                        .collect::<Vec<_>>()}
                }
            }
            SidebarProvider(class = "appshell__body", shortcut = false) {
                AppSidebar()
                SidebarInset(class = "appshell__inset") {
                    PageBody()
                }
            }
        }
    }
}
