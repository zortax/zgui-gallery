use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn NativeSelectGroups() -> impl IntoView {
    view! {
        NativeSelect(default_value = "geist", a11y:label = "Font") {
            NativeSelectOptGroup(label = "Sans serif") {
                NativeSelectOption(value = "geist") {"Geist"}
                NativeSelectOption(value = "inter") {"Inter"}
                NativeSelectOption(value = "space-grotesk") {"Space Grotesk"}
            }
            NativeSelectOptGroup(label = "Serif") {
                NativeSelectOption(value = "newsreader") {"Newsreader"}
            }
            NativeSelectOptGroup(label = "Monospace") {
                NativeSelectOption(value = "geist-mono") {"Geist Mono"}
                NativeSelectOption(value = "jetbrains-mono") {"JetBrains Mono"}
            }
        }
    }
}
