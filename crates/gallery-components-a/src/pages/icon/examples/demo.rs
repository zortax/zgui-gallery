use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui_icons::prelude::*;
use zgui_ui_icons::set::{chevron, mark, status, ui};

const CSS: &str = include_str!("demo.css");

#[component]
pub fn IconDemo() -> impl IntoView {
    install_stylesheet("example-icon-demo", CSS);

    view! {
        column(class = "icon-demo") {
            row(class = "icon-demo__row") {
                Icon(icon = ui::SEARCH, size = IconSize::Xl)
                Icon(icon = mark::CHECK, size = IconSize::Xl)
                Icon(icon = mark::PLUS, size = IconSize::Xl)
                Icon(icon = chevron::CHEVRON_RIGHT, size = IconSize::Xl)
                Icon(icon = status::INFO, size = IconSize::Xl)
                Icon(icon = status::ALERT_TRIANGLE, size = IconSize::Xl)
                Icon(icon = ui::ELLIPSIS, size = IconSize::Xl)
            }
            row(class = "icon-demo__line") {
                Icon(icon = status::CHECK_CIRCLE, class = "icon-demo__ok")
                text {"Two-factor authentication is on"}
                spacer()
                Icon(icon = chevron::CHEVRON_RIGHT, label = "Open")
            }
        }
    }
}
