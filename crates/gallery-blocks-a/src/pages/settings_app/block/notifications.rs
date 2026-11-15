use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::prefs::{PreferencesStoreFields, bind, use_preferences};

/// What reaches the reader by email and on their devices, and how much of it.
#[component]
pub fn NotificationsPane() -> impl IntoView {
    let prefs = use_preferences();

    view! {
        SettingsGroup {
            SettingsGroupLabel {"Notify me about"}
            SettingsGroupDescription {"Applies to email and push alike."}
            RadioGroup(
                value = bind(prefs.notify()),
                label = "Notify me about",
                class = "prefs-radios"
            ) {
                NotifyOption(value = "all", label = "All new messages")
                NotifyOption(value = "mentions", label = "Direct messages and mentions")
                NotifyOption(value = "none", label = "Nothing")
            }
        }
        SettingsGroup {
            SettingsGroupLabel {"Email"}
            SettingsItem(
                label = "Product updates",
                description = "New features and improvements, about once a month."
            ) {
                Switch(checked = bind(prefs.product_updates()), {..use_settings_item_attrs()})
            }
            SettingsItem(
                label = "Security alerts",
                description = "Sign-ins from new devices and password changes. Always on.",
                disabled = true
            ) {
                Switch(
                    checked = bind(prefs.security_alerts()),
                    disabled = true,
                    {..use_settings_item_attrs()}
                )
            }
            SettingsItem(
                label = "Weekly digest",
                description = "A summary of your team's week, every Monday."
            ) {
                Switch(checked = bind(prefs.weekly_digest()), {..use_settings_item_attrs()})
            }
            SettingsItem(
                label = "Mentions",
                description = "When someone mentions you in a comment."
            ) {
                Switch(checked = bind(prefs.mentions()), {..use_settings_item_attrs()})
            }
        }
        SettingsGroup {
            SettingsGroupLabel {"Push"}
            SettingsItem(label = "Direct messages", description = "Messages sent only to you.") {
                Switch(checked = bind(prefs.direct_messages()), {..use_settings_item_attrs()})
            }
            SettingsItem(
                label = "Reminders",
                description = "Due dates and snoozed conversations."
            ) {
                Switch(checked = bind(prefs.reminders()), {..use_settings_item_attrs()})
            }
        }
    }
}

/// One choice of the radio group, with its label beside it.
#[component]
fn NotifyOption(value: &'static str, label: &'static str) -> impl IntoView {
    let radio = NodeRef::new();
    let name = NodeRef::new();

    view! {
        row(class = "prefs-radio") {
            RadioGroupItem(value = value, node_ref = radio, labelled_by = name)
            Label(node_ref = name, control = radio) {{label}}
        }
    }
}
