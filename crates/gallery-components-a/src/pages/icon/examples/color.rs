use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui_icons::prelude::*;
use zgui_ui_icons::set::status::{ALERT_CIRCLE, ALERT_TRIANGLE, CHECK_CIRCLE, INFO};

const CSS: &str = include_str!("color.css");

#[component]
pub fn IconColor() -> impl IntoView {
    install_stylesheet("example-icon-color", CSS);

    view! {
        column(class = "icon-tones") {
            // No colour prop: the icon is filled with the text colour around it.
            row(class = "icon-tones__row icon-tone-success") {
                Icon(icon = CHECK_CIRCLE)
                text {"Backup completed"}
            }
            row(class = "icon-tones__row icon-tone-warning") {
                Icon(icon = ALERT_TRIANGLE)
                text {"Certificate expires in 6 days"}
            }
            row(class = "icon-tones__row icon-tone-danger") {
                Icon(icon = ALERT_CIRCLE)
                text {"Payment failed"}
            }
            row(class = "icon-tones__row icon-tone-muted") {
                Icon(icon = INFO)
                text {"Last synced 4 minutes ago"}
            }
            // `--zgui-fill` paints the icon differently from the text beside it.
            row(class = "icon-tones__row") {
                Icon(icon = INFO, class = "icon-own-fill")
                text {"An icon with a fill of its own"}
            }
        }
    }
}
