use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("badge.css");

const MEI: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/avatars/mei.png");
const SAM: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/avatars/sam.png");
const LUCIA: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/avatars/lucia.png");

#[component]
pub fn AvatarWithBadge() -> impl IntoView {
    install_stylesheet("example-avatar-badge", CSS);

    view! {
        row(class = "doc-row presence-row") {
            Avatar(size = AvatarSize::Lg, label = "Mei Tanaka") {
                AvatarFallback {"MT"}
                AvatarImage(src = MEI)
                AvatarBadge(label = "Online", class = "presence", attr:data-status = "online")
            }
            Avatar(size = AvatarSize::Lg, label = "Sam Rivera") {
                AvatarFallback {"SR"}
                AvatarImage(src = SAM)
                AvatarBadge(label = "Away", class = "presence", attr:data-status = "away")
            }
            Avatar(size = AvatarSize::Lg, label = "Lucía Fernández") {
                AvatarFallback {"LF"}
                AvatarImage(src = LUCIA)
                AvatarBadge(label = "Do not disturb", class = "presence", attr:data-status = "busy")
            }
            Avatar(size = AvatarSize::Lg, label = "Kai Nakamura") {
                AvatarFallback {"KN"}
                AvatarBadge(label = "Offline", class = "presence", attr:data-status = "offline")
            }
            Avatar(size = AvatarSize::Lg, label = "Amara Okafor, verified") {
                AvatarFallback {"AO"}
                AvatarBadge(label = "Verified", class = "verified") {
                    Lucide(icon = lucide::CHECK, class = "verified__tick")
                }
            }
        }
    }
}
