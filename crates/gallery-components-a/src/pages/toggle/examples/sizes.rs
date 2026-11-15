use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn ToggleSizes() -> impl IntoView {
    view! {
        row(class = "doc-row") {
            Toggle(variant = ToggleVariant::Outline, size = ToggleSize::Sm, label = "Underline") {
                Lucide(icon = lucide::UNDERLINE)
            }
            Toggle(variant = ToggleVariant::Outline, label = "Underline") {
                Lucide(icon = lucide::UNDERLINE)
            }
            Toggle(variant = ToggleVariant::Outline, size = ToggleSize::Lg, label = "Underline") {
                Lucide(icon = lucide::UNDERLINE)
            }
            Toggle(variant = ToggleVariant::Outline, size = ToggleSize::Sm) {"Small"}
            Toggle(variant = ToggleVariant::Outline) {"Medium"}
            Toggle(variant = ToggleVariant::Outline, size = ToggleSize::Lg) {"Large"}
        }
    }
}
