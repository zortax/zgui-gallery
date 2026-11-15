use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const MONTHS: [&str; 6] = ["January", "February", "March", "April", "May", "June"];
const DESKTOP: [f64; 6] = [186.0, 305.0, 237.0, 73.0, 209.0, 214.0];
const MOBILE: [f64; 6] = [80.0, 200.0, 120.0, 190.0, 130.0, 140.0];

fn points(values: [f64; 6]) -> Vec<Datum> {
    MONTHS
        .iter()
        .zip(values)
        .map(|(month, value)| Datum::new(*month, value))
        .collect()
}

#[component]
pub fn ChartDemo() -> impl IntoView {
    install_stylesheet("example-chart-demo", include_str!("demo.css"));
    // Each series picks one of the theme's five chart colours with `toned`.
    let visitors = vec![
        Series::new("Desktop", points(DESKTOP)).toned(1),
        Series::new("Mobile", points(MOBILE)).toned(2),
    ];

    view! {
        Card(class = "chart-demo") {
            CardHeader {
                CardTitle {"Bar chart — multiple"}
                CardDescription {"January – June 2026"}
            }
            CardContent {
                Chart(
                    series = visitors,
                    kind = ChartKind::Bar,
                    width = 692.0,
                    height = 280.0,
                    label = "Visitors by device, January to June"
                )
            }
            CardFooter {
                column(class = "chart-demo__footer") {
                    row(class = "chart-demo__trend") {
                        "Trending up by 5.2% this month"
                        Lucide(icon = lucide::TRENDING_UP, size = IconSize::Sm)
                    }
                    text(class = "chart-demo__muted") {
                        "Showing total visitors for the last 6 months"
                    }
                }
            }
        }
    }
}
