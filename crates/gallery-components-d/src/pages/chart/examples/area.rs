use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const WEEKS: [&str; 8] = ["W1", "W2", "W3", "W4", "W5", "W6", "W7", "W8"];
const SIGNUPS: [f64; 8] = [320.0, 410.0, 380.0, 520.0, 610.0, 580.0, 700.0, 760.0];
const CHURNED: [f64; 8] = [120.0, 140.0, 110.0, 160.0, 150.0, 170.0, 140.0, 130.0];

fn weekly(values: [f64; 8]) -> Vec<Datum> {
    WEEKS
        .iter()
        .zip(values)
        .map(|(week, value)| Datum::new(*week, value))
        .collect()
}

#[component]
pub fn ChartArea() -> impl IntoView {
    // Drawn in order: the larger series first, so the smaller one sits on top of it.
    let users = vec![
        Series::new("Sign-ups", weekly(SIGNUPS)).toned(2),
        Series::new("Churned", weekly(CHURNED)).toned(5),
    ];

    view! {
        Chart(
            series = users,
            kind = ChartKind::Area,
            width = 600.0,
            height = 240.0,
            indicator = ChartIndicator::Dashed,
            label = "Weekly sign-ups and churned accounts"
        )
    }
}
