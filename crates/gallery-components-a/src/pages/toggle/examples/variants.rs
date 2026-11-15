use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn ToggleVariants() -> impl IntoView {
    view! {
        column(class = "doc-stack") {
            row(class = "doc-row") {
                Toggle(label = "Bold") { Lucide(icon = lucide::BOLD) }
                Toggle(label = "Italic", default_pressed = true) { Lucide(icon = lucide::ITALIC) }
                Toggle {"Default"}
            }
            row(class = "doc-row") {
                Toggle(variant = ToggleVariant::Outline, label = "Bold") {
                    Lucide(icon = lucide::BOLD)
                }
                Toggle(variant = ToggleVariant::Outline, label = "Italic", default_pressed = true) {
                    Lucide(icon = lucide::ITALIC)
                }
                Toggle(variant = ToggleVariant::Outline) {"Outline"}
            }
        }
    }
}
