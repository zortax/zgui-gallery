use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn ToggleDemo() -> impl IntoView {
    view! {
        row(class = "doc-row") {
            Toggle(
                variant = ToggleVariant::Outline,
                size = ToggleSize::Sm,
                default_pressed = true
            ) {
                Lucide(icon = lucide::BOOKMARK)
                "Bookmark"
            }
            Toggle(variant = ToggleVariant::Outline, size = ToggleSize::Sm) {
                Lucide(icon = lucide::STAR)
                "Star"
            }
            Toggle(variant = ToggleVariant::Outline, size = ToggleSize::Sm) {
                Lucide(icon = lucide::HEART)
                "Like"
            }
        }
    }
}
