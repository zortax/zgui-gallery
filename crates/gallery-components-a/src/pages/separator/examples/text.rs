use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("text.css");

#[component]
pub fn SeparatorWithText() -> impl IntoView {
    install_stylesheet("example-separator-text", CSS);

    view! {
        column(class = "sign-in") {
            Button(class = "sign-in__wide") {
                Lucide(icon = lucide::MAIL)
                "Continue with email"
            }
            row(class = "divider") {
                Separator(class = "divider__rule")
                text(class = "divider__text") {"or continue with"}
                Separator(class = "divider__rule")
            }
            row(class = "sign-in__providers") {
                Button(variant = ButtonVariant::Outline, class = "sign-in__wide") {
                    Lucide(icon = lucide::GITHUB)
                    "GitHub"
                }
                Button(variant = ButtonVariant::Outline, class = "sign-in__wide") {
                    Lucide(icon = lucide::GITLAB)
                    "GitLab"
                }
            }
        }
    }
}
