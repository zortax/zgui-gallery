use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("item.css");

const MEI: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/avatars/mei.png");
const THEO: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/avatars/theo.png");

#[component]
pub fn ItemHeaderFooter() -> impl IntoView {
    install_stylesheet("example-item", CSS);

    view! {
        column(class = "item-stack") {
            Item(variant = ItemVariant::Outline) {
                ItemHeader {
                    row(class = "item-inline") {
                        Lucide(icon = lucide::GIT_PULL_REQUEST, class = "item-open")
                        text(class = "item-muted-text") {"acme/storefront #1284"}
                    }
                    Badge(variant = BadgeVariant::Success) {"Ready to merge"}
                }
                ItemContent {
                    ItemTitle {"Add Apple Pay to the checkout"}
                    ItemDescription {"The payment sheet, a fallback for older devices, and tests."}
                }
                ItemFooter {
                    AvatarGroup(size = AvatarSize::Sm) {
                        Avatar(size = AvatarSize::Sm, src = MEI, label = "Mei Tanaka") {"MT"}
                        Avatar(size = AvatarSize::Sm, src = THEO, label = "Theo Laurent") {"TL"}
                    }
                    row(class = "item-inline item-muted-text") {
                        Lucide(icon = lucide::MESSAGE_SQUARE, size = IconSize::Sm)
                        text {"12"}
                        text {"·"}
                        text {"updated 2h ago"}
                    }
                }
            }
            Item(variant = ItemVariant::Outline) {
                ItemHeader {
                    row(class = "item-inline") {
                        Lucide(icon = lucide::GIT_PULL_REQUEST, class = "item-draft")
                        text(class = "item-muted-text") {"acme/storefront #1279"}
                    }
                    Badge(variant = BadgeVariant::Outline) {"Draft"}
                }
                ItemContent {
                    ItemTitle {"Migrate image pipeline to AVIF"}
                    ItemDescription {"Work in progress: encoder settings still need tuning."}
                }
                ItemFooter {
                    Avatar(size = AvatarSize::Sm, label = "Kai Nakamura") {"KN"}
                    text(class = "item-muted-text") {"updated yesterday"}
                }
            }
        }
    }
}
