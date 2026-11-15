use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

/// A card written only in tokens: it follows every theme and both schemes without a line of
/// theme-specific CSS.
#[component]
pub fn TokenStatCards() -> impl IntoView {
    install_stylesheet("example-tokens-stat-card", include_str!("stat_card.css"));

    view! {
        row(class = "stats") {
            StatCard(label = "Revenue", value = "$48,210", change = "+12.4%", up = true)
            StatCard(label = "Churn", value = "2.1%", change = "+0.3%", up = false)
            StatCard(label = "Active users", value = "9,284", change = "+4.9%", up = true)
        }
    }
}

#[component]
fn StatCard(
    #[prop(into)] label: String,
    #[prop(into)] value: String,
    #[prop(into)] change: String,
    up: bool,
) -> impl IntoView {
    view! {
        column(class = "stat") {
            text(class = "stat__label") {{label}}
            text(class = "stat__value") {{value}}
            row(class = "stat__change", attr:data-trend = if up { "up" } else { "down" }) {
                Lucide(icon = if up { lucide::TRENDING_UP } else { lucide::TRENDING_DOWN })
                text {{change}}
            }
        }
    }
}
