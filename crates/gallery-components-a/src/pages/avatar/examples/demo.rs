use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("demo.css");

const AMARA: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/avatars/amara.png");
const JONAS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/avatars/jonas.png");
const MEI: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/avatars/mei.png");
const THEO: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/avatars/theo.png");

#[component]
pub fn AvatarDemo() -> impl IntoView {
    install_stylesheet("example-avatar-demo", CSS);

    view! {
        row(class = "avatar-demo") {
            Avatar(size = AvatarSize::Lg, src = AMARA, label = "Amara Okafor") {"AO"}
            Avatar(size = AvatarSize::Lg, src = JONAS, label = "Jonas Weber", class = "squircle") {
                "JW"
            }
            Avatar(size = AvatarSize::Lg, label = "Kai Nakamura") {"KN"}
            AvatarGroup(size = AvatarSize::Lg) {
                Avatar(size = AvatarSize::Lg, src = MEI, label = "Mei Tanaka") {"MT"}
                Avatar(size = AvatarSize::Lg, src = THEO, label = "Theo Laurent") {"TL"}
                Avatar(size = AvatarSize::Lg, label = "Lucía Fernández") {"LF"}
                AvatarGroupCount {"+5"}
            }
        }
    }
}
