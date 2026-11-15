use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::Orientation;

#[component]
pub fn TabsVertical() -> impl IntoView {
    install_stylesheet("example-tabs-vertical", include_str!("vertical.css"));

    view! {
        Tabs(
            default_value = "general",
            orientation = Orientation::Vertical,
            label = "Preferences",
            class = "tabs-vertical"
        ) {
            TabsList(class = "tabs-vertical__list") {
                TabsTrigger(value = "general") {
                    Lucide(icon = lucide::SETTINGS)
                    "General"
                }
                TabsTrigger(value = "notifications") {
                    Lucide(icon = lucide::BELL)
                    "Notifications"
                }
                TabsTrigger(value = "security") {
                    Lucide(icon = lucide::SHIELD_CHECK)
                    "Security"
                }
                TabsTrigger(value = "billing") {
                    Lucide(icon = lucide::CREDIT_CARD)
                    "Billing"
                }
            }
            TabsContent(value = "general") {
                column(class = "tabs-vertical__panel") {
                    text(class = "tabs-vertical__title") {"General"}
                    text(class = "tabs-vertical__text") {"Language, time zone and start page."}
                }
            }
            TabsContent(value = "notifications") {
                column(class = "tabs-vertical__panel") {
                    text(class = "tabs-vertical__title") {"Notifications"}
                    text(class = "tabs-vertical__text") {"Email digests and push alerts."}
                }
            }
            TabsContent(value = "security") {
                column(class = "tabs-vertical__panel") {
                    text(class = "tabs-vertical__title") {"Security"}
                    text(class = "tabs-vertical__text") {"Password, passkeys and sessions."}
                }
            }
            TabsContent(value = "billing") {
                column(class = "tabs-vertical__panel") {
                    text(class = "tabs-vertical__title") {"Billing"}
                    text(class = "tabs-vertical__text") {"Plan, payment method and invoices."}
                }
            }
        }
    }
}
