use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn BadgeDemo() -> impl IntoView {
    view! {
        column(class = "doc-stack") {
            row(class = "doc-row") {
                Badge {"Badge"}
                Badge(variant = BadgeVariant::Secondary) {"Secondary"}
                Badge(variant = BadgeVariant::Destructive) {"Destructive"}
                Badge(variant = BadgeVariant::Outline) {"Outline"}
            }
            row(class = "doc-row") {
                Badge(variant = BadgeVariant::Secondary) {
                    Lucide(icon = lucide::BADGE_CHECK)
                    "Verified"
                }
                Badge(variant = BadgeVariant::Success) {"8"}
                Badge(variant = BadgeVariant::Destructive) {"99"}
                Badge(variant = BadgeVariant::Outline) {"20+"}
            }
        }
    }
}
