use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("spinner.css");

#[component]
pub fn SpinnerColors() -> impl IntoView {
    install_stylesheet("example-spinner", CSS);

    view! {
        row(class = "spin-row") {
            Spinner(class = "spin-lg spin-primary")
            Spinner(class = "spin-lg spin-success")
            Spinner(class = "spin-lg spin-warning")
            Spinner(class = "spin-lg spin-destructive")
            Spinner(class = "spin-lg spin-muted")
        }
    }
}
