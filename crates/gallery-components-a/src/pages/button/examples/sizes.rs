use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn ButtonSizes() -> impl IntoView {
    view! {
        column(class = "doc-stack") {
            row(class = "doc-row") {
                Button(size = ButtonSize::Xs) {"Extra small"}
                Button(size = ButtonSize::Sm) {"Small"}
                Button(size = ButtonSize::Md) {"Medium"}
                Button(size = ButtonSize::Lg) {"Large"}
            }
            row(class = "doc-row") {
                Button(
                    size = ButtonSize::IconXs,
                    variant = ButtonVariant::Outline,
                    a11y:label = "Add"
                ) {
                    Lucide(icon = lucide::PLUS)
                }
                Button(
                    size = ButtonSize::IconSm,
                    variant = ButtonVariant::Outline,
                    a11y:label = "Add"
                ) {
                    Lucide(icon = lucide::PLUS)
                }
                Button(
                    size = ButtonSize::Icon,
                    variant = ButtonVariant::Outline,
                    a11y:label = "Add"
                ) {
                    Lucide(icon = lucide::PLUS)
                }
                Button(
                    size = ButtonSize::IconLg,
                    variant = ButtonVariant::Outline,
                    a11y:label = "Add"
                ) {
                    Lucide(icon = lucide::PLUS)
                }
            }
        }
    }
}
