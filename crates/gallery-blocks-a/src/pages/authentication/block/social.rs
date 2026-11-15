use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

/// The single sign-on buttons and the "or continue with" rule under them.
#[component]
pub fn SocialButtons() -> impl IntoView {
    let toasts = use_toaster();
    let connect = move |provider: &'static str| {
        move |_: &mut EventCx<'_, events::Click>| {
            if let Some(toasts) = toasts {
                toasts.push(
                    Toast::new(format!("Redirecting to {provider}…")).kind(ToastKind::Loading),
                );
            }
        }
    };

    view! {
        column(class = "auth-social") {
            box(class = "auth-social__buttons") {
                Button(variant = ButtonVariant::Outline, on:click = connect("GitHub")) {
                    Lucide(icon = lucide::GITHUB)
                    text {"GitHub"}
                }
                Button(variant = ButtonVariant::Outline, on:click = connect("GitLab")) {
                    Lucide(icon = lucide::GITLAB)
                    text {"GitLab"}
                }
                Button(variant = ButtonVariant::Outline, on:click = connect("Apple")) {
                    Lucide(icon = lucide::APPLE)
                    text {"Apple"}
                }
            }
            row(class = "auth-social__rule") {
                Separator(class = "auth-social__line")
                text {"or continue with email"}
                Separator(class = "auth-social__line")
            }
        }
    }
}
