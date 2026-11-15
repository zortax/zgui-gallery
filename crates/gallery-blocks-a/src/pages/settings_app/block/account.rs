use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::prefs::{PreferencesStoreFields, bind, use_preferences};

/// Language and region, sign-in security and connected accounts.
#[component]
pub fn AccountPane() -> impl IntoView {
    let prefs = use_preferences();
    let github = RwSignal::new_local(true);

    view! {
        SettingsGroup {
            SettingsGroupLabel {"Language and region"}
            SettingsGroupDescription {"How dates, numbers and the interface are written."}
            SettingsItem(label = "Language") {
                Select(value = bind(prefs.language())) {
                    SelectTrigger(class = "prefs-control", {..use_settings_item_attrs()}) {
                        SelectValue()
                    }
                    SelectContent {
                        SelectItem(value = "en") {"English"}
                        SelectItem(value = "de") {"Deutsch"}
                        SelectItem(value = "fr") {"Français"}
                        SelectItem(value = "ja") {"日本語"}
                    }
                }
            }
            SettingsItem(label = "Time zone", description = "Used for due dates and reminders.") {
                Select(value = bind(prefs.timezone())) {
                    SelectTrigger(class = "prefs-control", {..use_settings_item_attrs()}) {
                        SelectValue()
                    }
                    SelectContent {
                        SelectItem(value = "america-new-york") {"New York (UTC−4)"}
                        SelectItem(value = "europe-london") {"London (UTC+1)"}
                        SelectItem(value = "europe-berlin") {"Berlin (UTC+2)"}
                        SelectItem(value = "asia-tokyo") {"Tokyo (UTC+9)"}
                    }
                }
            }
        }
        SettingsGroup {
            SettingsGroupLabel {"Security"}
            SettingsGroupDescription {"Keep your account yours."}
            SettingsItem(
                label = "Two-factor authentication",
                description = "Ask for a code from your authenticator app when signing in."
            ) {
                Switch(checked = bind(prefs.two_factor()), {..use_settings_item_attrs()})
            }
            SettingsItem(
                label = "Active sessions",
                description = "Signed in on 3 devices: this Mac, an iPhone and a Linux laptop."
            ) {
                Button(variant = ButtonVariant::Outline, size = ButtonSize::Sm) {
                    "Sign out others"
                }
            }
        }
        SettingsGroup {
            SettingsGroupLabel {"Connected accounts"}
            SettingsItem(
                label = "GitHub",
                description = "Link pull requests and deployments to your tasks."
            ) {
                // Both states share one cell, as wide as the wider, so connecting or
                // disconnecting never moves the row's control.
                stack(
                    class = "prefs-connect",
                    attr:data-connected = move || github.get().then(|| "true".to_owned())
                ) {
                    row(class = "prefs-connect__on") {
                        Badge(variant = BadgeVariant::Success) {
                            Lucide(icon = lucide::CHECK, size = IconSize::Sm)
                            text {"Connected"}
                        }
                        Button(
                            variant = ButtonVariant::Outline,
                            size = ButtonSize::Sm,
                            on:click = move |_| github.set(false)
                        ) {"Disconnect"}
                    }
                    row(class = "prefs-connect__off") {
                        Button(
                            variant = ButtonVariant::Outline,
                            size = ButtonSize::Sm,
                            on:click = move |_| github.set(true)
                        ) {
                            Lucide(icon = lucide::GITHUB, size = IconSize::Sm)
                            text {"Connect"}
                        }
                    }
                }
            }
        }
    }
}
