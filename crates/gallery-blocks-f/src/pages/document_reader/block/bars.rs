use zgui::prelude::*;
use zgui::{component, view};

/// Flash writes per day, normalised to Admit-all: one group of bars per trace, one bar per
/// policy.
const WRITES: [(&str, [f32; 4]); 4] = [
    ("A", [1.00, 0.74, 0.83, 0.68]),
    ("B", [1.00, 0.79, 0.86, 0.73]),
    ("C", [1.00, 0.70, 0.80, 0.66]),
    ("D", [1.00, 0.77, 0.84, 0.70]),
];

const POLICIES: [(&str, &str); 4] = [
    ("reader-ink-all", "Admit-all"),
    ("reader-ink-prob", "Probabilistic"),
    ("reader-ink-react", "Reactive"),
    ("reader-ink-tide", "Tidewater"),
];

/// A grouped bar chart drawn with boxes: each bar is as tall as its share of the axis.
#[component]
pub fn BarChart() -> impl IntoView {
    let groups = WRITES
        .iter()
        .map(|(trace, values)| {
            let bars = values
                .iter()
                .zip(POLICIES)
                .map(|(v, (class, _))| {
                    view! {
                        box(
                            class = format!("reader-bar {class}"),
                            style:height = {Some(format!("{}%", v / 1.2 * 100.0))}
                        )
                    }
                    .into_view()
                })
                .collect::<Vec<_>>();
            view! {
                column(class = "reader-bars__group") {
                    row(class = "reader-bars__bars") {{bars}}
                    box(class = "reader-bars__label") {{format!("Trace {trace}")}}
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>();
    let legend = POLICIES
        .iter()
        .map(|(class, label)| {
            view! {
                row(class = "reader-plot__key") {
                    box(class = format!("reader-plot__swatch {class}"))
                    text {{*label}}
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>();
    let rules = [0.0_f32, 0.25, 0.5, 0.75, 1.0]
        .iter()
        .map(|v| {
            let top = Some(format!("{}%", (1.0 - v / 1.2) * 100.0));
            view! {
                box(class = "reader-bars__rule", style:top = {top.clone()})
                text(class = "reader-plot__ytick", style:top = {top}) {{format!("{v:.2}")}}
            }
            .into_view()
        })
        .collect::<Vec<_>>();
    view! {
        column(class = "reader-art reader-art--bars reader-plot") {
            row(class = "reader-plot__legend") {{legend}}
            box(class = "reader-plot__ytitle") {"Flash writes, relative to Admit-all"}
            box(class = "reader-plot__area reader-bars") {
                {rules}
                row(class = "reader-bars__groups") {{groups}}
            }
        }
    }
}
