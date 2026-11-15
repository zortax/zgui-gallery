use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn ToggleDisabled() -> impl IntoView {
    view! {
        row(class = "doc-row") {
            Toggle(disabled = true, label = "Bold") { Lucide(icon = lucide::BOLD) }
            Toggle(disabled = true, default_pressed = true, label = "Italic") {
                Lucide(icon = lucide::ITALIC)
            }
            Toggle(variant = ToggleVariant::Outline, disabled = true) {
                Lucide(icon = lucide::LOCK)
                "Locked"
            }
        }
    }
}
