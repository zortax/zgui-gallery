use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("styled.css");

#[component]
pub fn ProgressStyled() -> impl IntoView {
    install_stylesheet("example-progress-styled", CSS);

    view! {
        column(class = "progress-styles") {
            Progress(value = Some(92.0), label = "Tests passing", class = "bar-success bar-thin")
            Progress(value = Some(64.0), label = "Error budget used", class = "bar-danger")
            Progress(value = Some(38.0), label = "Fundraiser", class = "bar-gradient bar-thick")
        }
    }
}
