use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn FieldSeparators() -> impl IntoView {
    view! {
        FieldGroup {
            Field {
                Button(variant = ButtonVariant::Outline) {
                    Lucide(icon = lucide::GITHUB)
                    "Continue with GitHub"
                }
            }
            FieldSeparator {"Or continue with"}
            Field {
                FieldLabel {"Email"}
                Input(label = "Email", placeholder = "you@example.com")
            }
            Field {
                Button {"Send magic link"}
            }
        }
    }
}
