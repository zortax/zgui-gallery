use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("styled.css");

#[component]
pub fn SeparatorStyled() -> impl IntoView {
    install_stylesheet("example-separator-styled", CSS);

    view! {
        column(class = "sep-styles") {
            column(class = "sep-styles__case") {
                text {"Faded ends"}
                Separator(class = "sep-fade")
            }
            column(class = "sep-styles__case") {
                text {"Primary, two pixels"}
                Separator(class = "sep-strong")
            }
            column(class = "sep-styles__case") {
                text {"Short and centred"}
                Separator(class = "sep-short")
            }
        }
    }
}
