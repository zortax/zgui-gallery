use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

type Stat = (&'static str, &'static str, [f64; 10], ChartKind, usize);

const STATS: [Stat; 3] = [
    (
        "Active users",
        "12,480",
        [8.0, 9.0, 8.5, 10.0, 11.0, 10.5, 12.0, 11.8, 12.2, 12.5],
        ChartKind::Area,
        1,
    ),
    (
        "Orders",
        "1,284",
        [30.0, 42.0, 38.0, 51.0, 46.0, 58.0, 54.0, 61.0, 57.0, 66.0],
        ChartKind::Bar,
        2,
    ),
    (
        "Error rate",
        "0.42%",
        [0.9, 0.8, 0.85, 0.7, 0.6, 0.65, 0.5, 0.48, 0.45, 0.42],
        ChartKind::Line,
        5,
    ),
];

#[component]
pub fn ChartSizes() -> impl IntoView {
    install_stylesheet("example-chart-sizes", include_str!("sizes.css"));

    view! {
        box(class = "chart-sizes") {
            {STATS
                .into_iter()
                .map(|(label, value, history, kind, tone)| {
                    let points = history
                        .iter()
                        .enumerate()
                        .map(|(day, v)| Datum::new(format!("Day {}", day + 1), *v))
                        .collect();
                    view! {
                        Card(class = "chart-sizes__card") {
                            text(class = "chart-sizes__label") {{label}}
                            text(class = "chart-sizes__value") {{value}}
                            // Small charts: no legend, few ticks, the tooltip still works.
                            Chart(
                                series = vec![Series::new(label, points).toned(tone)],
                                kind = kind,
                                width = 260.0,
                                height = 72.0,
                                ticks = 2_usize,
                                legend = false,
                                label = format!("{label}, last 10 days"),
                                class = "chart-sizes__spark"
                            )
                        }
                    }
                    .into_view()
                })
                .collect::<Vec<_>>()}
        }
    }
}
