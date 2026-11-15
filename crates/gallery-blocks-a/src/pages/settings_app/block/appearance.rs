use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::Orientation;

use super::prefs::{PreferencesStoreFields, bind, use_preferences};

/// The themes on offer, each drawn as a small picture of the interface in it.
const THEMES: &[(&str, &str, &str)] = &[
    ("light", "Light", lucide::SUN),
    ("dark", "Dark", lucide::MOON),
    ("system", "System", lucide::MONITOR),
];

/// Theme, font and motion.
#[component]
pub fn AppearancePane() -> impl IntoView {
    let prefs = use_preferences();

    view! {
        SettingsGroup {
            SettingsGroupLabel {"Theme"}
            SettingsGroupDescription {"Choose how Acme looks to you. System follows your desktop."}
            RadioGroup(
                value = bind(prefs.theme()),
                label = "Theme",
                orientation = Orientation::Horizontal,
                class = "prefs-themes"
            ) {
                {THEMES
                    .iter()
                    .map(|(value, label, icon)| {
                        view! { ThemeCard(value = value, label = label, icon = icon) }
                            .into_view()
                    })
                    .collect::<Vec<_>>()}
            }
        }
        SettingsGroup {
            SettingsGroupLabel {"Text"}
            SettingsItem(label = "Font", description = "Used across the interface.") {
                Select(value = bind(prefs.font())) {
                    SelectTrigger(class = "prefs-control", {..use_settings_item_attrs()}) {
                        SelectValue()
                    }
                    SelectContent {
                        SelectItem(value = "geist") {"Geist"}
                        SelectItem(value = "inter") {"Inter"}
                        SelectItem(value = "space-grotesk") {"Space Grotesk"}
                        SelectItem(value = "jetbrains-mono") {"JetBrains Mono"}
                    }
                }
            }
            SettingsItem(
                label = "Reduce motion",
                description = "Replace sliding and zooming with simple fades."
            ) {
                Switch(checked = bind(prefs.reduce_motion()), {..use_settings_item_attrs()})
            }
        }
    }
}

/// A radio button drawn as a card with a picture of the theme.
#[component]
fn ThemeCard(value: &'static str, label: &'static str, icon: &'static str) -> impl IntoView {
    let prefs = use_preferences();
    let radio = NodeRef::new();
    let name = NodeRef::new();
    let chosen = move || prefs.theme().get() == value;

    view! {
        column(
            class = "prefs-theme",
            attr:data-state = move || chosen().then(|| "checked".to_owned()),
            on:click = move |_| prefs.theme().set(value.to_owned())
        ) {
            box(class = "prefs-theme__shot", attr:data-theme = value) {
                box(class = "prefs-theme__side")
                column(class = "prefs-theme__page") {
                    box(class = "prefs-theme__line")
                    box(class = "prefs-theme__line prefs-theme__line--short")
                    box(class = "prefs-theme__button")
                }
            }
            row(class = "prefs-theme__label") {
                RadioGroupItem(value = value, node_ref = radio, labelled_by = name)
                Lucide(icon = icon, size = IconSize::Sm)
                Label(node_ref = name, control = radio) {{label}}
            }
        }
    }
}
