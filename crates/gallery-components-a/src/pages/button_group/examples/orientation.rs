use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn ButtonGroupOrientations() -> impl IntoView {
    view! {
        row(class = "doc-row") {
            ButtonGroup(a11y:label = "Text alignment") {
                Button(variant = ButtonVariant::Outline) {"Left"}
                Button(variant = ButtonVariant::Outline) {"Centre"}
                Button(variant = ButtonVariant::Outline) {"Right"}
            }
            ButtonGroup(orientation = ButtonGroupOrientation::Vertical, a11y:label = "Zoom") {
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Icon,
                    a11y:label = "Zoom in"
                ) {
                    Lucide(icon = lucide::PLUS)
                }
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Icon,
                    a11y:label = "Zoom out"
                ) {
                    Lucide(icon = lucide::MINUS)
                }
            }
        }
    }
}
