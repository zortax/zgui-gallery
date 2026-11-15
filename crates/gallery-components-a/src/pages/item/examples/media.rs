use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("item.css");

const AMARA: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/avatars/amara.png");
const JONAS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/avatars/jonas.png");
const MEI: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/avatars/mei.png");

#[component]
pub fn ItemMediaKinds() -> impl IntoView {
    install_stylesheet("example-item", CSS);

    view! {
        column(class = "item-stack") {
            Item(variant = ItemVariant::Outline) {
                ItemMedia(variant = ItemMediaVariant::Icon) {
                    Lucide(icon = lucide::SHIELD_ALERT)
                }
                ItemContent {
                    ItemTitle {"New sign-in from Firefox on Linux"}
                    ItemDescription {"Berlin, Germany · 2 minutes ago"}
                }
                ItemActions {
                    Button(size = ButtonSize::Sm) {"Review"}
                }
            }
            Item(variant = ItemVariant::Outline) {
                ItemMedia {
                    Avatar(size = AvatarSize::Lg, src = AMARA, label = "Amara Okafor") {"AO"}
                }
                ItemContent {
                    ItemTitle {"Amara Okafor"}
                    ItemDescription {"Last seen 5 months ago"}
                }
                ItemActions {
                    Button(
                        variant = ButtonVariant::Outline,
                        size = ButtonSize::IconSm,
                        a11y:label = "Invite Amara"
                    ) {
                        Lucide(icon = lucide::PLUS)
                    }
                }
            }
            Item(variant = ItemVariant::Outline) {
                ItemMedia {
                    AvatarGroup {
                        Avatar(src = JONAS, label = "Jonas Weber") {"JW"}
                        Avatar(src = MEI, label = "Mei Tanaka") {"MT"}
                        Avatar(label = "Kai Nakamura") {"KN"}
                    }
                }
                ItemContent {
                    ItemTitle {"No team members"}
                    ItemDescription {"Invite your team to collaborate."}
                }
                ItemActions {
                    Button(variant = ButtonVariant::Outline, size = ButtonSize::Sm) {"Invite"}
                }
            }
        }
    }
}
