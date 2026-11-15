use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::Store;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::account::AccountPaneProps;
use super::appearance::AppearancePaneProps;
use super::danger::DangerPaneProps;
use super::notifications::NotificationsPaneProps;
use super::prefs::Preferences;
use super::profile::ProfilePaneProps;

const CSS: &str = include_str!("block.css");

/// The pages down the side, with their icons.
const PAGES: &[(&str, &str, &str)] = &[
    ("profile", "Profile", lucide::USER),
    ("account", "Account", lucide::SETTINGS),
    ("notifications", "Notifications", lucide::BELL),
    ("appearance", "Appearance", lucide::PALETTE),
    ("danger", "Danger zone", lucide::TRIANGLE_ALERT),
];

/// A settings screen: a page list, and a pane of grouped settings for each page.
#[component]
pub fn SettingsBlock() -> impl IntoView {
    install_stylesheet("block-settings", CSS);
    provide_local_context(Store::new(Preferences::default()));

    view! {
        column(class = "prefs") {
            column(class = "prefs__header") {
                text(class = "prefs__title") {"Settings"}
                text(class = "prefs__lead") {
                    "Manage your profile, notifications and how Acme looks."
                }
            }
            Settings(default_page = "profile", label = "Settings", class = "prefs__settings") {
                SettingsPages(label = "Settings pages") {
                    {PAGES
                        .iter()
                        .map(|(value, label, icon)| {
                            view! {
                                SettingsPage(value = *value) {
                                    Lucide(icon = *icon, size = IconSize::Sm)
                                    text {{*label}}
                                }
                            }
                            .into_view()
                        })
                        .collect::<Vec<_>>()}
                }
                SettingsPane(value = "profile") { ProfilePane() }
                SettingsPane(value = "account") { AccountPane() }
                SettingsPane(value = "notifications") { NotificationsPane() }
                SettingsPane(value = "appearance") { AppearancePane() }
                SettingsPane(value = "danger") { DangerPane() }
            }
        }
    }
}
