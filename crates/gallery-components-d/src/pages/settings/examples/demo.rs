use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn SettingsDemo() -> impl IntoView {
    install_stylesheet("example-settings-demo", include_str!("demo.css"));

    view! {
        Settings(default_page = "general", label = "Preferences", class = "settings-demo") {
            SettingsPages {
                SettingsPage(value = "general") {
                    Lucide(icon = lucide::SETTINGS)
                    "General"
                }
                SettingsPage(value = "appearance") {
                    Lucide(icon = lucide::PALETTE)
                    "Appearance"
                }
                SettingsPage(value = "notifications") {
                    Lucide(icon = lucide::BELL)
                    "Notifications"
                }
                SettingsPage(value = "privacy") {
                    Lucide(icon = lucide::SHIELD_CHECK)
                    "Privacy"
                }
                SettingsPage(value = "labs", disabled = true) {
                    Lucide(icon = lucide::FLASK_CONICAL)
                    "Labs"
                }
            }
            SettingsPane(value = "general") { General() }
            SettingsPane(value = "appearance") { Appearance() }
            SettingsPane(value = "notifications") { Notifications() }
            SettingsPane(value = "privacy") { Privacy() }
            SettingsPane(value = "labs") { text {"Nothing to try yet."} }
        }
    }
}

/// A pane's content is rebuilt each time it is shown, so each is a small component.
#[component]
fn General() -> impl IntoView {
    view! {
        SettingsGroup {
            SettingsGroupLabel {"Startup"}
            SettingsGroupDescription {"What happens when the app opens."}
            SettingsItem(label = "Language") {
                Select(default_value = "en".to_owned()) {
                    SelectTrigger(class = "settings-demo__select", {..use_settings_item_attrs()}) {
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
            SettingsItem(
                label = "Reopen last project",
                description = "Restore the windows and tabs from your last session."
            ) {
                Switch(default_checked = true, {..use_settings_item_attrs()})
            }
            SettingsItem(
                label = "Check for updates",
                description = "Download updates in the background."
            ) {
                Switch(default_checked = true, {..use_settings_item_attrs()})
            }
        }
        SettingsGroup {
            SettingsGroupLabel {"Files"}
            SettingsItem(label = "Autosave", description = "Save edits after a short pause.") {
                Switch({..use_settings_item_attrs()})
            }
            SettingsItem(label = "Default folder") {
                Button(variant = ButtonVariant::Outline, size = ButtonSize::Sm) {
                    Lucide(icon = lucide::FOLDER_OPEN)
                    "~/Projects"
                }
            }
        }
    }
}

#[component]
fn Appearance() -> impl IntoView {
    view! {
        SettingsGroup {
            SettingsGroupLabel {"Theme"}
            SettingsItem(label = "Colour scheme") {
                ToggleGroup(
                    default_value = vec!["system".to_owned()],
                    variant = ToggleVariant::Outline,
                    size = ToggleSize::Sm,
                    {..use_settings_item_attrs()}
                ) {
                    ToggleGroupItem(value = "light", label = "Light") {
                        Lucide(icon = lucide::SUN)
                    }
                    ToggleGroupItem(value = "dark", label = "Dark") {
                        Lucide(icon = lucide::MOON)
                    }
                    ToggleGroupItem(value = "system", label = "System") {
                        Lucide(icon = lucide::MONITOR)
                    }
                }
            }
            SettingsItem(label = "Interface size", description = "Scales text and controls.") {
                Slider(
                    default_value = 100.0,
                    min = 80.0,
                    max = 140.0,
                    step = 10.0,
                    class = "settings-demo__slider",
                    {..use_settings_item_attrs()}
                )
            }
            SettingsItem(
                label = "Reduce motion",
                description = "Turn off non-essential animation."
            ) {
                Switch({..use_settings_item_attrs()})
            }
        }
    }
}

#[component]
fn Notifications() -> impl IntoView {
    view! {
        SettingsGroup {
            SettingsGroupLabel {"Email"}
            SettingsItem(label = "Mentions", description = "When someone @mentions you.") {
                Switch(default_checked = true, {..use_settings_item_attrs()})
            }
            SettingsItem(label = "Weekly digest", description = "A summary every Monday.") {
                Switch({..use_settings_item_attrs()})
            }
        }
        SettingsGroup {
            SettingsGroupLabel {"Desktop"}
            SettingsItem(label = "Show previews") {
                Switch(default_checked = true, {..use_settings_item_attrs()})
            }
            SettingsItem(label = "Play a sound") {
                Switch({..use_settings_item_attrs()})
            }
        }
    }
}

#[component]
fn Privacy() -> impl IntoView {
    view! {
        SettingsGroup {
            SettingsGroupLabel {"Data"}
            SettingsGroupDescription {"Nothing leaves this machine unless you allow it."}
            SettingsItem(
                label = "Share usage statistics",
                description = "Anonymous counts of which features are used."
            ) {
                Switch({..use_settings_item_attrs()})
            }
            SettingsItem(
                label = "Crash reports",
                description = "Send a report when the app crashes."
            ) {
                Switch(default_checked = true, {..use_settings_item_attrs()})
            }
            SettingsItem(
                label = "Browsing history",
                description = "Removes recent files and searches."
            ) {
                Button(variant = ButtonVariant::Destructive, size = ButtonSize::Sm) {
                    "Clear history"
                }
            }
        }
    }
}
