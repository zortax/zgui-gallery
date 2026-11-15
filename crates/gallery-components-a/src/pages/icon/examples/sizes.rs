use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui_icons::prelude::*;
use zgui_ui_icons::set::status::INFO;

const CSS: &str = include_str!("sizes.css");

#[component]
pub fn IconSizes() -> impl IntoView {
    install_stylesheet("example-icon-sizes", CSS);

    view! {
        column(class = "icon-sizes") {
            row(class = "icon-sizes__row") {
                column(class = "icon-sizes__case") {
                    Icon(icon = INFO, size = IconSize::Sm)
                    text {"Sm · 12px"}
                }
                column(class = "icon-sizes__case") {
                    Icon(icon = INFO)
                    text {"Md · 16px"}
                }
                column(class = "icon-sizes__case") {
                    Icon(icon = INFO, size = IconSize::Lg)
                    text {"Lg · 20px"}
                }
                column(class = "icon-sizes__case") {
                    Icon(icon = INFO, size = IconSize::Xl)
                    text {"Xl · 24px"}
                }
            }
            // The sizes are tokens: one declaration resizes every Md icon below it.
            row(class = "icon-sizes__row icon-sizes__big") {
                column(class = "icon-sizes__case") {
                    Icon(icon = INFO)
                    text {"--zui-icon-md: 40px"}
                }
            }
        }
    }
}
