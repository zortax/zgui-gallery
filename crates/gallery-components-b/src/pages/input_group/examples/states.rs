use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn InputGroupStates() -> impl IntoView {
    view! {
        column(class = "doc-stack") {
            InputGroup(disabled = true) {
                InputGroupAddon {
                    Lucide(icon = lucide::LOCK)
                }
                InputGroupInput(
                    default_value = "billing@acme.com",
                    disabled = true,
                    a11y:label = "Billing email"
                )
            }
            InputGroup(invalid = true) {
                InputGroupAddon {
                    Lucide(icon = lucide::MAIL)
                }
                InputGroupInput(
                    default_value = "billing@acme",
                    invalid = true,
                    a11y:label = "Email"
                )
                InputGroupAddon(align = InputGroupAddonAlign::InlineEnd) {
                    Lucide(icon = lucide::CIRCLE_ALERT, label = "Invalid address")
                }
            }
        }
    }
}
