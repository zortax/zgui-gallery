use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const ORDERS: [(&str, f64); 7] = [
    ("Mon", 148.0),
    ("Tue", 172.0),
    ("Wed", 160.0),
    ("Thu", 191.0),
    ("Fri", 236.0),
    ("Sat", 284.0),
    ("Sun", 203.0),
];

#[component]
pub fn ChartKinds() -> impl IntoView {
    install_stylesheet("example-chart-kinds", include_str!("kinds.css"));
    let chosen = RwSignal::new_local(vec!["bar".to_owned()]);
    let kind = move || match chosen.get().first().map(String::as_str) {
        Some("line") => ChartKind::Line,
        Some("area") => ChartKind::Area,
        _ => ChartKind::Bar,
    };
    let orders = || {
        vec![Series::new(
            "Orders",
            ORDERS
                .iter()
                .map(|(day, value)| Datum::new(*day, *value))
                .collect(),
        )]
    };

    view! {
        column(class = "chart-kinds") {
            ToggleGroup(value = chosen, variant = ToggleVariant::Outline, label = "Chart kind") {
                ToggleGroupItem(value = "bar") {"Bar"}
                ToggleGroupItem(value = "line") {"Line"}
                ToggleGroupItem(value = "area") {"Area"}
            }
            // The kind is fixed for a mounted chart, so a new kind builds a new chart.
            {move || view! {
                Chart(series = orders(), kind = kind(), width = 560.0, label = "Orders per day")
            }}
        }
    }
}
