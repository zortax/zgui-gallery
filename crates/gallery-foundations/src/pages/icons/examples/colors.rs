use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_icons::prelude::*;
use zgui_ui_icons::set::status::{ALERT_TRIANGLE, CHECK_CIRCLE, CROSS_CIRCLE, INFO};

#[component]
pub fn IconColors() -> impl IntoView {
    install_stylesheet("example-icons-colors", include_str!("colors.css"));

    view! {
        column(class = "icon-colors") {
            // No colour prop: an icon is drawn in its computed `color`, like text.
            row(class = "icon-colors__row") {
                Icon(icon = INFO, size = IconSize::Xl, class = "tone-info")
                Icon(icon = CHECK_CIRCLE, size = IconSize::Xl, class = "tone-success")
                Icon(icon = ALERT_TRIANGLE, size = IconSize::Xl, class = "tone-warning")
                Icon(icon = CROSS_CIRCLE, size = IconSize::Xl, class = "tone-danger")
                Lucide(icon = lucide::HEART, size = IconSize::Xl, class = "tone-danger")
                Lucide(icon = lucide::LEAF, size = IconSize::Xl, class = "tone-success")
            }
            // Inside a component it follows the component's text: a destructive button's icon is
            // white because its label is.
            row(class = "icon-colors__row") {
                Button(variant = ButtonVariant::Destructive) {
                    Lucide(icon = lucide::TRASH_2)
                    "Delete"
                }
                Button(variant = ButtonVariant::Outline) {
                    Icon(icon = CHECK_CIRCLE)
                    "Approve"
                }
                Button(variant = ButtonVariant::Ghost, class = "hover-tint") {
                    Lucide(icon = lucide::STAR)
                    "Hover me"
                }
            }
            // `--zgui-fill` paints a zgui-ui icon, `--zgui-stroke` a stroked Lucide one,
            // independently of the text around it.
            row(class = "icon-colors__row icon-colors__mixed") {
                Icon(icon = INFO, size = IconSize::Lg, class = "fill-info")
                text {"An info mark in the info colour, beside text in the foreground colour."}
            }
        }
    }
}
