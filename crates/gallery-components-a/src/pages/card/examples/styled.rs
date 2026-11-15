use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("styled.css");

#[component]
pub fn CardStyled() -> impl IntoView {
    install_stylesheet("example-card-styled", CSS);

    view! {
        box(class = "doc-grid-3 styled-cards") {
            Card(class = "card-flat") {
                CardHeader {
                    CardTitle {"Flat"}
                    CardDescription {"No shadow and a muted fill, for cards inside cards."}
                }
            }
            Card(class = "card-dashed") {
                CardHeader {
                    CardTitle {"Dashed"}
                    CardDescription {"A drop target or a slot waiting for content."}
                }
                CardContent {
                    Button(variant = ButtonVariant::Ghost, size = ButtonSize::Sm) {
                        Lucide(icon = lucide::PLUS)
                        "Add widget"
                    }
                }
            }
            Card(class = "card-highlight") {
                CardHeader {
                    CardTitle {"Highlighted"}
                    CardDescription {"A primary border and a faint tint for the card to notice."}
                }
            }
        }
    }
}
