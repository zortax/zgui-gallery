use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const QUARTERS: [&str; 4] = ["Q1", "Q2", "Q3", "Q4"];
const REGIONS: [(&str, [f64; 4]); 5] = [
    ("North America", [420.0, 460.0, 510.0, 580.0]),
    ("Europe", [380.0, 400.0, 390.0, 450.0]),
    ("Asia Pacific", [260.0, 310.0, 370.0, 420.0]),
    ("Latin America", [120.0, 150.0, 140.0, 180.0]),
    ("Africa", [60.0, 75.0, 90.0, 110.0]),
];

#[component]
pub fn ChartTones() -> impl IntoView {
    // Tones 1 to 5 are the theme's --zui-color-chart-1 … -5; a sixth series wraps to tone 1.
    let regions = REGIONS
        .iter()
        .enumerate()
        .map(|(at, (name, values))| {
            let points = QUARTERS
                .iter()
                .zip(values)
                .map(|(q, v)| Datum::new(*q, *v))
                .collect();
            Series::new(*name, points).toned(at + 1)
        })
        .collect::<Vec<_>>();

    view! {
        Chart(
            series = regions,
            width = 640.0,
            height = 260.0,
            ticks = 4_usize,
            label = "Revenue by region and quarter, in thousands"
        )
    }
}
