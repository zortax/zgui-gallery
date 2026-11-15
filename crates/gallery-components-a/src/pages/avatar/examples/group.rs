use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const AMARA: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/avatars/amara.png");
const JONAS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/avatars/jonas.png");
const MEI: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/avatars/mei.png");
const THEO: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/avatars/theo.png");

#[component]
pub fn AvatarGroups() -> impl IntoView {
    view! {
        column(class = "doc-stack") {
            AvatarGroup(size = AvatarSize::Sm) {
                Avatar(size = AvatarSize::Sm, src = AMARA, label = "Amara Okafor") {"AO"}
                Avatar(size = AvatarSize::Sm, src = JONAS, label = "Jonas Weber") {"JW"}
                Avatar(size = AvatarSize::Sm, src = MEI, label = "Mei Tanaka") {"MT"}
                AvatarGroupCount {"+12"}
            }
            AvatarGroup {
                Avatar(src = AMARA, label = "Amara Okafor") {"AO"}
                Avatar(src = JONAS, label = "Jonas Weber") {"JW"}
                Avatar(src = MEI, label = "Mei Tanaka") {"MT"}
                Avatar(src = THEO, label = "Theo Laurent") {"TL"}
                AvatarGroupCount {"+3"}
            }
            AvatarGroup(size = AvatarSize::Lg) {
                Avatar(size = AvatarSize::Lg, src = THEO, label = "Theo Laurent") {"TL"}
                Avatar(size = AvatarSize::Lg, label = "Kai Nakamura") {"KN"}
                AvatarGroupCount(a11y:label = "Invite people") {
                    Lucide(icon = lucide::PLUS)
                }
            }
        }
    }
}
