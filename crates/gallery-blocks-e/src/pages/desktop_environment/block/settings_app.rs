use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::appearance_page::AppearancePageProps;
use super::desktop::Desktop;
use super::dock_page::DockPageProps;

/// The pages of Settings.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Page {
    Appearance,
    Dock,
}

/// Settings: its pages on the left, and the page on the right. Both pages stay mounted in one
/// cell and cross-fade, so switching keeps each page's scroll position and moves nothing.
#[component]
pub fn SettingsApp(desktop: Desktop) -> impl IntoView {
    let page = RwSignal::new_local(Page::Appearance);
    let tab = move |which: Page, icon: &'static str, name: &'static str| {
        let current = move || page.get() == which;
        view! {
            control(
                class = "de-settings__tab",
                tabindex = Focus::Sequential,
                attr:data-current = move || Some(current().to_string()),
                a11y:role = {Role::Tab},
                a11y:label = name,
                a11y:selected = current,
                on:click = move |_| page.set(which)
            ) {
                Lucide(icon = icon, size = IconSize::Sm)
                text(class = "de-settings__tab-name") {{name}}
            }
        }
    };
    let shown = move |which: Page| move || Some((page.get() == which).to_string());

    view! {
        row(class = "de-settings") {
            column(class = "de-settings__side", a11y:role = {Role::TabList}, a11y:label = "Settings") {
                {tab(Page::Appearance, lucide::PALETTE, "Appearance")}
                {tab(Page::Dock, lucide::APP_WINDOW, "Multitasking")}
            }
            stack(class = "de-settings__pages") {
                box(class = "de-settings__page", attr:data-shown = shown(Page::Appearance)) {
                    AppearancePage(desktop = desktop)
                }
                box(class = "de-settings__page", attr:data-shown = shown(Page::Dock)) {
                    DockPage(desktop = desktop)
                }
            }
        }
    }
}
