use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("spinner.css");

#[component]
pub fn SpinnerEmpty() -> impl IntoView {
    install_stylesheet("example-spinner", CSS);

    view! {
        Empty {
            EmptyHeader {
                EmptyMedia(variant = EmptyMediaVariant::Icon) {
                    Spinner(label = "Processing your request")
                }
                EmptyTitle {"Processing your request"}
                EmptyDescription {
                    "Please wait while we import your workspace. Don't close this window."
                }
            }
            EmptyContent {
                Button(variant = ButtonVariant::Outline, size = ButtonSize::Sm) {"Cancel"}
            }
        }
    }
}
