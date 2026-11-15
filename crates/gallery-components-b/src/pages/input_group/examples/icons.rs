use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn InputGroupIcons() -> impl IntoView {
    view! {
        column(class = "doc-stack") {
            InputGroup {
                InputGroupAddon {
                    Lucide(icon = lucide::MAIL)
                }
                InputGroupInput(placeholder = "you@example.com", a11y:label = "Email")
            }
            InputGroup {
                InputGroupAddon {
                    Lucide(icon = lucide::CREDIT_CARD)
                }
                InputGroupInput(default_value = "4242 4242 4242 4242", a11y:label = "Card number")
                InputGroupAddon(align = InputGroupAddonAlign::InlineEnd) {
                    Lucide(icon = lucide::CIRCLE_CHECK, label = "Card number is valid")
                }
            }
            InputGroup {
                InputGroupInput(placeholder = "Where to?", a11y:label = "Destination")
                InputGroupAddon(align = InputGroupAddonAlign::InlineEnd) {
                    Lucide(icon = lucide::MAP_PIN)
                }
            }
        }
    }
}
