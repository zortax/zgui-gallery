use zgui::prelude::*;
use zgui::{component, view};

use super::reader::flag;

const HORIZONS: [&str; 6] = ["30 s", "60 s", "90 s", "120 s", "150 s", "180 s"];

/// Write reduction in percent, by sampling interval (rows) and horizon (columns).
const SAVED: [(&str, [u8; 6]); 4] = [
    ("1 s", [24, 31, 33, 32, 29, 25]),
    ("2 s", [23, 31, 32, 31, 28, 24]),
    ("5 s", [20, 28, 30, 29, 26, 22]),
    ("10 s", [15, 22, 25, 24, 21, 18]),
];

/// A heat map as a grid of cells, each tinted by its value between the smallest and the largest
/// and labelled with it.
#[component]
pub fn HeatMap() -> impl IntoView {
    let (low, high) = (15.0_f32, 33.0_f32);
    let mut cells = vec![view! { box(class = "reader-heat__corner") {"Interval"} }.into_view()];
    cells.extend(
        HORIZONS
            .iter()
            .map(|h| view! { box(class = "reader-heat__head") {{*h}} }.into_view()),
    );
    for (interval, values) in SAVED {
        cells.push(view! { box(class = "reader-heat__head") {{interval}} }.into_view());
        for v in values {
            let share = (f32::from(v) - low) / (high - low);
            // The tint is content, like the colours of a printed figure.
            let fill = format!(
                "color-mix(in oklab, #1f5f8b {:.0}%, #f1efe6)",
                12.0 + share * 80.0
            );
            cells.push(
                view! {
                    box(
                        class = "reader-heat__cell",
                        style:background-color = {Some(fill)},
                        attr:data-dark = flag(share > 0.55)
                    ) {{v.to_string()}}
                }
                .into_view(),
            );
        }
    }
    view! {
        column(class = "reader-art reader-art--heat") {
            box(class = "reader-heat") {{cells}}
            box(class = "reader-plot__xtitle") {"Forecast horizon the gate acts on"}
        }
    }
}
