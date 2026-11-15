use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("skeleton.css");

#[component]
pub fn SkeletonCard() -> impl IntoView {
    install_stylesheet("example-skeleton", CSS);

    view! {
        column(class = "sk-card") {
            // The cover keeps the picture's proportions, so nothing jumps when it arrives.
            AspectRatio(ratio = 16.0 / 9.0) {
                Skeleton(style:border-radius = "var(--zui-radius-xl)")
            }
            Skeleton(style:width = "80%", style:height = "18px")
            Skeleton(style:width = "60%", style:height = "14px")
        }
    }
}
