use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("dashboard.css");

#[component]
pub fn SkeletonDashboard() -> impl IntoView {
    install_stylesheet("example-skeleton-dashboard", CSS);

    view! {
        column(class = "sk-dash") {
            box(class = "sk-dash__stats") {
                {(0..3)
                    .map(|_| {
                        view! {
                            Card {
                                CardHeader(class = "sk-dash__stat-head") {
                                    Skeleton(style:width = "50%", style:height = "12px")
                                    Skeleton(style:width = "70%", style:height = "28px")
                                }
                            }
                        }
                        .into_view()
                    })
                    .collect::<Vec<_>>()}
            }
            Card {
                CardHeader {
                    Skeleton(style:width = "30%", style:height = "16px")
                    Skeleton(style:width = "45%", style:height = "12px")
                }
                CardContent {
                    // Bars of a chart that has not loaded, sized like the real thing.
                    row(class = "sk-dash__chart") {
                        {[60, 85, 45, 70, 95, 55, 80, 65, 90, 50]
                            .iter()
                            .map(|height| {
                                let height = Some(format!("{height}%"));
                                view! { Skeleton(class = "sk-dash__bar", style:height = height) }
                                    .into_view()
                            })
                            .collect::<Vec<_>>()}
                    }
                }
            }
        }
    }
}
