use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const HOURS: [&str; 8] = ["06", "08", "10", "12", "14", "16", "18", "20"];
const READS: [f64; 8] = [12.0, 48.0, 61.0, 55.0, 70.0, 66.0, 40.0, 22.0];
const WRITES: [f64; 8] = [4.0, 18.0, 25.0, 30.0, 28.0, 33.0, 15.0, 8.0];

#[component]
pub fn ChartLegend() -> impl IntoView {
    install_stylesheet("example-chart-legend", include_str!("legend.css"));
    let hourly = |values: [f64; 8]| -> Vec<Datum> {
        HOURS
            .iter()
            .zip(values)
            .map(|(hour, v)| Datum::new(format!("{hour}:00"), v))
            .collect()
    };
    let traffic = vec![
        Series::new("Reads", hourly(READS)).toned(1),
        Series::new("Writes", hourly(WRITES)).toned(4),
    ];

    view! {
        // The chart's own key is turned off and a separate one sits above the plot.
        ChartContainer(class = "chart-legend") {
            column {
                ChartLegendContent(
                    align = LegendAlign::Top,
                    label = "Operations",
                    class = "chart-legend__key",
                    entries = vec![
                        LegendEntry::new("Reads", "var(--zui-color-chart-1)"),
                        LegendEntry::new("Writes", "var(--zui-color-chart-4)"),
                    ]
                )
                Chart(
                    series = traffic,
                    kind = ChartKind::Line,
                    width = 560.0,
                    height = 220.0,
                    legend = false,
                    label = "Database operations per second, by hour"
                )
            }
        }
    }
}
