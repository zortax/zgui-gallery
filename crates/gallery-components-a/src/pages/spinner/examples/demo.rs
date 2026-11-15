use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("spinner.css");

#[component]
pub fn SpinnerDemo() -> impl IntoView {
    install_stylesheet("example-spinner", CSS);

    view! {
        Item(variant = ItemVariant::Muted, class = "spin-item") {
            ItemMedia {
                Spinner(label = "Processing payment")
            }
            ItemContent {
                ItemTitle {"Processing payment…"}
            }
            ItemContent {
                text(class = "spin-amount") {"$100.00"}
            }
        }
    }
}
