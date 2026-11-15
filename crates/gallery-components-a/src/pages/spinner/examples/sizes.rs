use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("spinner.css");

#[component]
pub fn SpinnerSizes() -> impl IntoView {
    install_stylesheet("example-spinner", CSS);

    view! {
        row(class = "spin-row") {
            Spinner(class = "spin-sm")
            Spinner()
            Spinner(class = "spin-lg")
            Spinner(class = "spin-xl")
        }
    }
}
