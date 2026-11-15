use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("item.css");

#[component]
pub fn ItemVariants() -> impl IntoView {
    install_stylesheet("example-item", CSS);

    view! {
        column(class = "item-stack") {
            Item {
                ItemContent {
                    ItemTitle {"Default"}
                    ItemDescription {"Transparent, for rows inside a list or a card."}
                }
                ItemActions {
                    Button(variant = ButtonVariant::Outline, size = ButtonSize::Sm) {"Open"}
                }
            }
            Item(variant = ItemVariant::Outline) {
                ItemContent {
                    ItemTitle {"Outline"}
                    ItemDescription {"A border makes the row a surface of its own."}
                }
                ItemActions {
                    Button(variant = ButtonVariant::Outline, size = ButtonSize::Sm) {"Open"}
                }
            }
            Item(variant = ItemVariant::Muted) {
                ItemContent {
                    ItemTitle {"Muted"}
                    ItemDescription {"A faint fill sets the row a shade off the page."}
                }
                ItemActions {
                    Button(variant = ButtonVariant::Outline, size = ButtonSize::Sm) {"Open"}
                }
            }
        }
    }
}
