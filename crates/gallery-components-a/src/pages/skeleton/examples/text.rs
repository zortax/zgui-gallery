use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("text.css");

/// The width of each line, so the block reads as a paragraph rather than a grid.
const LINES: [&str; 5] = ["100%", "96%", "98%", "91%", "64%"];

#[component]
pub fn SkeletonText() -> impl IntoView {
    install_stylesheet("example-skeleton-text", CSS);

    view! {
        column(class = "sk-article") {
            Skeleton(style:width = "70%", style:height = "28px")
            row(class = "sk-article__byline") {
                Skeleton(style:width = "24px", style:height = "24px", class = "sk-article__dot")
                Skeleton(style:width = "160px", style:height = "12px")
            }
            column(class = "sk-article__body") {
                {LINES
                    .iter()
                    .map(|width| {
                        view! { Skeleton(style:width = *width, style:height = "12px") }.into_view()
                    })
                    .collect::<Vec<_>>()}
            }
        }
    }
}
