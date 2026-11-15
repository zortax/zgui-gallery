use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("skeleton.css");

#[component]
pub fn SkeletonDemo() -> impl IntoView {
    install_stylesheet("example-skeleton", CSS);

    view! {
        row(class = "sk-profile") {
            Skeleton(class = "sk-circle", style:width = "48px", style:height = "48px")
            column(class = "sk-lines") {
                Skeleton(style:width = "250px", style:height = "16px")
                Skeleton(style:width = "200px", style:height = "16px")
            }
        }
    }
}
