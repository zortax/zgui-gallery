use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("stats.css");

#[component]
pub fn CardStats() -> impl IntoView {
    install_stylesheet("example-card-stats", CSS);

    view! {
        box(class = "stats") {
            Card(class = "stat") {
                CardHeader {
                    CardDescription {"Total revenue"}
                    CardTitle(class = "stat__value") {"$45,231.89"}
                    CardAction {
                        Badge(variant = BadgeVariant::Outline) {
                            Lucide(icon = lucide::TRENDING_UP)
                            "+20.1%"
                        }
                    }
                }
                CardFooter(class = "stat__footer") {
                    text {"Trending up this month"}
                }
            }
            Card(class = "stat") {
                CardHeader {
                    CardDescription {"New customers"}
                    CardTitle(class = "stat__value") {"1,234"}
                    CardAction {
                        Badge(variant = BadgeVariant::Outline) {
                            Lucide(icon = lucide::TRENDING_DOWN)
                            "-4.5%"
                        }
                    }
                }
                CardFooter(class = "stat__footer") {
                    text {"Acquisition needs attention"}
                }
            }
            Card(class = "stat") {
                CardHeader {
                    CardDescription {"Active accounts"}
                    CardTitle(class = "stat__value") {"45,678"}
                    CardAction {
                        Badge(variant = BadgeVariant::Outline) {
                            Lucide(icon = lucide::TRENDING_UP)
                            "+12.5%"
                        }
                    }
                }
                CardFooter(class = "stat__footer") {
                    text {"Strong user retention"}
                }
            }
        }
    }
}
