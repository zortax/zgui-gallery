use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("fallback.css");

const AMARA: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/avatars/amara.png");

#[component]
pub fn AvatarFallbacks() -> impl IntoView {
    install_stylesheet("example-avatar-fallback", CSS);

    view! {
        row(class = "avatar-cases") {
            column(class = "avatar-case") {
                Avatar(size = AvatarSize::Lg, src = AMARA, label = "Amara Okafor") {"AO"}
                text(class = "avatar-case__note") {"Picture"}
            }
            column(class = "avatar-case") {
                // The file does not exist, so the initials behind the picture stay visible.
                Avatar(size = AvatarSize::Lg, src = "/no/such/picture.png", label = "Jonas Weber") {
                    "JW"
                }
                text(class = "avatar-case__note") {"Broken picture"}
            }
            column(class = "avatar-case") {
                Avatar(size = AvatarSize::Lg, label = "Mei Tanaka") {"MT"}
                text(class = "avatar-case__note") {"No picture"}
            }
            column(class = "avatar-case") {
                Avatar(size = AvatarSize::Lg, label = "Guest") {
                    Lucide(icon = lucide::USER)
                }
                text(class = "avatar-case__note") {"Icon fallback"}
            }
        }
    }
}
