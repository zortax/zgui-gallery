use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("empty.css");

#[component]
pub fn EmptySearch() -> impl IntoView {
    install_stylesheet("example-empty", CSS);

    view! {
        Empty {
            EmptyHeader {
                EmptyTitle(class = "empty-code") {"404"}
                EmptyTitle {"Page not found"}
                EmptyDescription {
                    "The page you're looking for doesn't exist. Try searching for what you need."
                }
            }
            EmptyContent {
                InputGroup(class = "empty-search") {
                    InputGroupAddon {
                        Lucide(icon = lucide::SEARCH)
                    }
                    InputGroupInput(placeholder = "Search pages…", a11y:label = "Search pages")
                    InputGroupAddon(align = InputGroupAddonAlign::InlineEnd) {
                        Kbd {"/"}
                    }
                }
                row(class = "empty-help") {
                    text {"Need help?"}
                    Button(variant = ButtonVariant::Link, size = ButtonSize::Xs) {"Contact support"}
                }
            }
        }
    }
}
