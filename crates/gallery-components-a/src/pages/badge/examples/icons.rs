use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn BadgeWithIcons() -> impl IntoView {
    view! {
        row(class = "doc-row") {
            Badge(variant = BadgeVariant::Secondary) {
                Lucide(icon = lucide::BADGE_CHECK)
                "Verified"
            }
            Badge(variant = BadgeVariant::Outline) {
                Lucide(icon = lucide::GIT_PULL_REQUEST)
                "In review"
            }
            Badge(variant = BadgeVariant::Destructive) {
                Lucide(icon = lucide::CIRCLE_X)
                "Failing"
            }
            Badge(variant = BadgeVariant::Warning) {
                Lucide(icon = lucide::FLASK_CONICAL)
                "Beta"
            }
            Badge(variant = BadgeVariant::Link) {
                "Changelog"
                Lucide(icon = lucide::ARROW_UP_RIGHT)
            }
        }
    }
}
