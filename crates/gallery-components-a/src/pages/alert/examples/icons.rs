use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("stack.css");

#[component]
pub fn AlertIcons() -> impl IntoView {
    install_stylesheet("example-alert-stack", CSS);

    view! {
        column(class = "alert-examples") {
            Alert(live = false, icon = false) {
                Lucide(icon = lucide::TERMINAL, class = "zui-alert__icon")
                AlertTitle {"Run the migration first"}
                AlertDescription {"cargo run -p migrate -- --database staging"}
            }
            Alert(live = false, icon = false) {
                Lucide(icon = lucide::CREDIT_CARD, class = "zui-alert__icon")
                AlertTitle {"Your card ending in 4242 expires next month"}
                AlertDescription {"Update your payment method to avoid an interruption."}
            }
            Alert(variant = AlertVariant::Destructive, live = false, icon = false) {
                Lucide(icon = lucide::WIFI_OFF, class = "zui-alert__icon")
                AlertTitle {"You are offline"}
                AlertDescription {"Changes are kept on this device and sync when you reconnect."}
            }
            Alert(live = false, icon = false) {
                AlertTitle {"No icon at all"}
                AlertDescription {"With icon = false the text starts at the left edge."}
            }
        }
    }
}
