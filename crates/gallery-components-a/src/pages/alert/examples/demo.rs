use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("demo.css");

#[component]
pub fn AlertDemo() -> impl IntoView {
    install_stylesheet("example-alert-demo", CSS);

    view! {
        column(class = "alert-stack") {
            // `icon = false` turns the variant's mark off; an icon of your own goes first.
            Alert(live = false, icon = false) {
                Lucide(icon = lucide::CIRCLE_CHECK, class = "zui-alert__icon")
                AlertTitle {"Success! Your changes have been saved"}
                AlertDescription {"This is an alert with icon, title and description."}
            }
            Alert(live = false, icon = false) {
                Lucide(icon = lucide::POPCORN, class = "zui-alert__icon")
                AlertTitle {"This alert has a title and an icon. No description."}
            }
            Alert(variant = AlertVariant::Destructive, live = false) {
                AlertTitle {"Unable to process your payment."}
                AlertDescription {
                    text {"Please verify your billing information and try again."}
                    column(class = "alert-list") {
                        text {"•  Check your card details"}
                        text {"•  Ensure sufficient funds"}
                        text {"•  Verify billing address"}
                    }
                }
            }
        }
    }
}
