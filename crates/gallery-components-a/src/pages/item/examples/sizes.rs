use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("item.css");

#[component]
pub fn ItemSizes() -> impl IntoView {
    install_stylesheet("example-item", CSS);

    view! {
        column(class = "item-stack") {
            Item(variant = ItemVariant::Outline) {
                ItemMedia(variant = ItemMediaVariant::Icon) {
                    Lucide(icon = lucide::INBOX)
                }
                ItemContent {
                    ItemTitle {"Md, the default"}
                    ItemDescription {"Sixteen pixels of padding and gap."}
                }
            }
            Item(variant = ItemVariant::Outline, size = ItemSize::Sm) {
                ItemMedia(variant = ItemMediaVariant::Icon) {
                    Lucide(icon = lucide::INBOX)
                }
                ItemContent {
                    ItemTitle {"Sm, for dense lists"}
                    ItemDescription {"Less vertical padding and a tighter gap."}
                }
            }
        }
    }
}
