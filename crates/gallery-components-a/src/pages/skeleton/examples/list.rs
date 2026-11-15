use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("list.css");

#[component]
pub fn SkeletonList() -> impl IntoView {
    install_stylesheet("example-skeleton-list", CSS);

    view! {
        column(class = "sk-list", a11y:label = "Loading members") {
            {(0..4)
                .map(|index| {
                    let name = if index % 2 == 0 { "140px" } else { "110px" };
                    view! {
                        row(class = "sk-list__row") {
                            Skeleton(class = "sk-list__avatar")
                            column(class = "sk-list__text") {
                                Skeleton(style:width = name, style:height = "14px")
                                Skeleton(style:width = "180px", style:height = "12px")
                            }
                            Skeleton(class = "sk-list__pill")
                        }
                    }
                    .into_view()
                })
                .collect::<Vec<_>>()}
        }
    }
}
