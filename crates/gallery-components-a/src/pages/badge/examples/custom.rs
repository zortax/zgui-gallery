use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

/// Topic labels tinted from the theme's chart palette, so they follow every theme and scheme.
const CSS: &str = include_str!("custom.css");

#[component]
pub fn BadgeCustom() -> impl IntoView {
    install_stylesheet("example-badge-custom", CSS);

    view! {
        row(class = "doc-row") {
            Badge(variant = BadgeVariant::Outline, class = "topic", attr:data-hue = "1") {"bug"}
            Badge(variant = BadgeVariant::Outline, class = "topic", attr:data-hue = "2") {
                "enhancement"
            }
            Badge(variant = BadgeVariant::Outline, class = "topic", attr:data-hue = "3") {
                "documentation"
            }
            Badge(variant = BadgeVariant::Outline, class = "topic", attr:data-hue = "4") {
                "good first issue"
            }
            Badge(variant = BadgeVariant::Outline, class = "topic", attr:data-hue = "5") {
                "performance"
            }
            Badge(class = "pill-new") {"New"}
        }
    }
}
