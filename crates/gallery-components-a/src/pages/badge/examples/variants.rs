use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn BadgeVariants() -> impl IntoView {
    view! {
        row(class = "doc-row") {
            Badge {"Default"}
            Badge(variant = BadgeVariant::Secondary) {"Secondary"}
            Badge(variant = BadgeVariant::Destructive) {"Destructive"}
            Badge(variant = BadgeVariant::Success) {"Success"}
            Badge(variant = BadgeVariant::Warning) {"Warning"}
            Badge(variant = BadgeVariant::Outline) {"Outline"}
            Badge(variant = BadgeVariant::Ghost) {"Ghost"}
            Badge(variant = BadgeVariant::Link) {"Link"}
        }
    }
}
