use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const REVENUE: [(&str, f64); 12] = [
    ("Jan", 42_100.0),
    ("Feb", 39_800.0),
    ("Mar", 47_250.0),
    ("Apr", 51_900.0),
    ("May", 49_300.0),
    ("Jun", 56_400.0),
    ("Jul", 61_200.0),
    ("Aug", 58_700.0),
    ("Sep", 64_900.0),
    ("Oct", 70_300.0),
    ("Nov", 68_100.0),
    ("Dec", 77_800.0),
];

#[component]
pub fn ChartLine() -> impl IntoView {
    install_stylesheet("example-chart-line", include_str!("line.css"));
    let revenue = vec![
        Series::new(
            "Revenue",
            REVENUE
                .iter()
                .map(|(month, value)| Datum::new(*month, *value))
                .collect(),
        )
        .toned(3),
    ];

    view! {
        Card(class = "chart-line") {
            CardHeader {
                CardTitle {"Monthly revenue"}
                CardDescription {"2025, in US dollars"}
                CardAction {
                    column(class = "chart-line__total") {
                        text(class = "chart-line__figure") {"$687,750"}
                        text(class = "chart-line__change") {"+18.4% on 2024"}
                    }
                }
            }
            CardContent {
                // The tooltip card marks the series with a stroke instead of a dot.
                Chart(
                    series = revenue,
                    kind = ChartKind::Line,
                    width = 576.0,
                    height = 220.0,
                    legend = false,
                    indicator = ChartIndicator::Line,
                    label = "Monthly revenue in 2025"
                )
            }
        }
    }
}
