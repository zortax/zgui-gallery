use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn ButtonWithIcons() -> impl IntoView {
    view! {
        row(class = "doc-row") {
            Button {
                Lucide(icon = lucide::MAIL)
                "Login with email"
            }
            Button(variant = ButtonVariant::Secondary) {
                Lucide(icon = lucide::GIT_BRANCH)
                "New branch"
            }
            Button(variant = ButtonVariant::Outline) {
                text {"Continue"}
                Lucide(icon = lucide::ARROW_RIGHT)
            }
            Button(variant = ButtonVariant::Destructive) {
                Lucide(icon = lucide::TRASH_2)
                "Delete"
            }
        }
    }
}
