use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("stack.css");

#[component]
pub fn AlertVariants() -> impl IntoView {
    install_stylesheet("example-alert-stack", CSS);

    view! {
        column(class = "alert-examples") {
            Alert(live = false) {
                AlertTitle {"Heads up!"}
                AlertDescription {"Copy any example from its code panel into your app."}
            }
            Alert(variant = AlertVariant::Destructive, live = false) {
                AlertTitle {"Your session has expired"}
                AlertDescription {"Please sign in again to continue where you left off."}
            }
        }
    }
}
