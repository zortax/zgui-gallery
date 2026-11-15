use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::ZONES;
use super::wizard::{Wizard, one_of};

/// Appearance, time zone and which emails to get.
#[component]
pub fn PreferencesStep(wizard: Wizard) -> impl IntoView {
    // The options are children the select may build more than once, so they are made by a
    // function rather than held in a list.
    let zones = || {
        ZONES
            .iter()
            .map(|&(value, label)| {
                view! { NativeSelectOption(value = value) {{label}} }.into_view()
            })
            .collect::<Vec<_>>()
    };

    view! {
        FieldGroup(class = "onboarding-fields") {
            Field {
                FieldLabel {"Appearance"}
                ToggleGroup(
                    value = one_of(wizard.theme),
                    variant = ToggleVariant::Outline,
                    spacing = 2.0,
                    label = "Appearance",
                    class = "onboarding-themes"
                ) {
                    ToggleGroupItem(value = "light", class = "onboarding-theme") {
                        Lucide(icon = lucide::SUN)
                        "Light"
                    }
                    ToggleGroupItem(value = "dark", class = "onboarding-theme") {
                        Lucide(icon = lucide::MOON)
                        "Dark"
                    }
                    ToggleGroupItem(value = "system", class = "onboarding-theme") {
                        Lucide(icon = lucide::MONITOR)
                        "System"
                    }
                }
            }
            Field {
                FieldLabel {"Time zone"}
                NativeSelect(value = wizard.zone, a11y:label = "Time zone") {
                    {zones()}
                }
            }
            FieldSeparator()
            Field(orientation = FieldOrientation::Horizontal) {
                FieldContent {
                    FieldTitle {"Weekly digest"}
                    FieldDescription {"A summary of what your team shipped, every Monday."}
                }
                Switch(checked = wizard.digest, a11y:label = "Weekly digest")
            }
            Field(orientation = FieldOrientation::Horizontal) {
                FieldContent {
                    FieldTitle {"Mentions"}
                    FieldDescription {"An email when someone mentions you and you're away."}
                }
                Switch(checked = wizard.mentions, a11y:label = "Mentions")
            }
            Field(orientation = FieldOrientation::Horizontal) {
                FieldContent {
                    FieldTitle {"Product tips"}
                    FieldDescription {"Occasional ideas for getting more out of the app."}
                }
                Switch(checked = wizard.tips, a11y:label = "Product tips")
            }
        }
    }
}
