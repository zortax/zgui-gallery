use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("item.css");

#[component]
pub fn ItemDemo() -> impl IntoView {
    install_stylesheet("example-item", CSS);

    view! {
        column(class = "item-stack") {
            Item(variant = ItemVariant::Outline) {
                ItemContent {
                    ItemTitle {"Basic item"}
                    ItemDescription {"A simple item with a title and a description."}
                }
                ItemActions {
                    Button(variant = ButtonVariant::Outline, size = ButtonSize::Sm) {"Action"}
                }
            }
            Item(variant = ItemVariant::Outline, size = ItemSize::Sm) {
                ItemMedia {
                    Lucide(icon = lucide::BADGE_CHECK)
                }
                ItemContent {
                    ItemTitle {"Your profile has been verified."}
                }
                ItemActions {
                    Lucide(icon = lucide::CHEVRON_RIGHT)
                }
            }
        }
    }
}
