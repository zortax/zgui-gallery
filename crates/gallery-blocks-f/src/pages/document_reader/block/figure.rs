//! The paper's figures: the system diagram, two plots, a bar chart and a heat map.

use zgui::prelude::*;
use zgui::{component, view};

use super::bars::BarChartProps;
use super::heatmap::HeatMapProps;
use super::model::Figure;
use super::overview::OverviewProps;
use super::plot::{Axis, Line, PlotProps};

#[component]
pub fn FigureArt(figure: Figure) -> impl IntoView {
    match figure {
        Figure::Overview => AnyView::new(view! { Overview() }),
        Figure::Pressure => AnyView::new(view! {
            box(class = "reader-art reader-art--pressure") {
                Plot(
                    x = {Axis {
                        min: 0.0,
                        max: 360.0,
                        log: false,
                        ticks: &[(0.0, "06:00"), (60.0, "07:00"), (120.0, "08:00"), (180.0, "09:00"),
                                 (240.0, "10:00"), (300.0, "11:00"), (360.0, "12:00")],
                        title: "Time of day",
                    }},
                    y = {Axis {
                        min: 0.0,
                        max: 3.5,
                        log: false,
                        ticks: &[(0.0, "0"), (1.0, "1"), (2.0, "2"), (3.0, "3")],
                        title: "Pressure (% of capacity per minute)",
                    }},
                    lines = {vec![
                        Line { points: vec![(0.0, 1.0), (360.0, 1.0)], class: "reader-ink-target", dashed: true },
                        Line { points: pressure(false), class: "reader-ink-observed", dashed: false },
                        Line { points: pressure(true), class: "reader-ink-forecast", dashed: false },
                    ]},
                    legend = {vec![("reader-ink-observed", "Observed"), ("reader-ink-forecast", "Forecast, 60 s ahead")]}
                )
            }
        }),
        Figure::Latency => AnyView::new(view! {
            box(class = "reader-art reader-art--latency") {
                Plot(
                    x = {Axis {
                        min: 0.1,
                        max: 100.0,
                        log: true,
                        ticks: &[(0.1, "0.1"), (1.0, "1"), (10.0, "10"), (100.0, "100")],
                        title: "Read latency (ms)",
                    }},
                    y = {Axis {
                        min: 0.0,
                        max: 1.0,
                        log: false,
                        ticks: &[(0.0, "0"), (0.25, ".25"), (0.5, ".5"), (0.75, ".75"), (1.0, "1")],
                        title: "Fraction of reads",
                    }},
                    lines = {vec![
                        Line { points: cdf(1.6, 19.2), class: "reader-ink-all", dashed: false },
                        Line { points: cdf(1.3, 13.0), class: "reader-ink-prob", dashed: false },
                        Line { points: cdf(1.4, 16.1), class: "reader-ink-react", dashed: false },
                        Line { points: cdf(1.2, 11.5), class: "reader-ink-tide", dashed: false },
                    ]},
                    legend = {vec![
                        ("reader-ink-all", "Admit-all"),
                        ("reader-ink-prob", "Probabilistic"),
                        ("reader-ink-react", "Reactive"),
                        ("reader-ink-tide", "Tidewater"),
                    ]}
                )
            }
        }),
        Figure::Lead => AnyView::new(view! {
            box(class = "reader-art reader-art--lead") {
                Plot(
                    x = {Axis {
                        min: 0.0,
                        max: 150.0,
                        log: false,
                        ticks: &[(0.0, "0"), (30.0, "30"), (60.0, "60"), (90.0, "90"), (120.0, "120"), (150.0, "150")],
                        title: "Lead before the burst (s)",
                    }},
                    y = {Axis {
                        min: 0.0,
                        max: 1.0,
                        log: false,
                        ticks: &[(0.0, "0"), (0.25, ".25"), (0.5, ".5"), (0.75, ".75"), (1.0, "1")],
                        title: "Fraction of caught bursts",
                    }},
                    lines = {vec![
                        Line { points: lead(47.0, 15.0), class: "reader-ink-observed", dashed: false },
                        Line { points: lead(71.0, 19.0), class: "reader-ink-tide", dashed: false },
                        Line { points: lead(33.0, 10.0), class: "reader-ink-prob", dashed: false },
                        Line { points: lead(52.0, 16.0), class: "reader-ink-react", dashed: false },
                    ]},
                    legend = {vec![
                        ("reader-ink-observed", "Trace A"),
                        ("reader-ink-tide", "Trace B"),
                        ("reader-ink-prob", "Trace C"),
                        ("reader-ink-react", "Trace D"),
                    ]}
                )
            }
        }),
        Figure::Writes => AnyView::new(view! { BarChart() }),
        Figure::Sensitivity => AnyView::new(view! { HeatMap() }),
    }
}

/// Six hours of pressure on Trace A, a sample a minute: a low daily swell and five bursts. The
/// forecast is the same curve a little ahead of itself and a little above it, as a 0.9 quantile
/// made a minute early is.
fn pressure(forecast: bool) -> Vec<(f64, f64)> {
    const BURSTS: [(f64, f64, f64); 5] = [
        (52.0, 1.8, 6.0),
        (131.0, 2.4, 9.0),
        (205.0, 1.3, 5.0),
        (268.0, 2.9, 11.0),
        (322.0, 1.6, 7.0),
    ];
    let at = |t: f64| {
        let swell = 0.22 + 0.08 * (t / 57.0).sin() + 0.03 * (t / 4.3).sin();
        swell
            + BURSTS
                .iter()
                .map(|(mid, height, width)| height * (-((t - mid) / width).powi(2)).exp())
                .sum::<f64>()
    };
    (0..=360)
        .map(|m| {
            let t = f64::from(m);
            let p = if forecast {
                at(t + 0.8) * 1.1 + 0.05 + 0.03 * (t / 2.9).cos()
            } else {
                at(t) + 0.025 * (t * 1.7).sin()
            };
            (t, p)
        })
        .collect()
}

/// The cumulative distribution of lead times with a given median and spread: a logistic curve,
/// held at zero for no lead at all.
fn lead(median: f64, spread: f64) -> Vec<(f64, f64)> {
    let f = |x: f64| 1.0 / (1.0 + (-(x - median) / spread).exp());
    let floor = f(0.0);
    (0..=150)
        .map(|s| {
            let x = f64::from(s);
            (x, (f(x) - floor) / (1.0 - floor))
        })
        .collect()
}

/// The cumulative distribution of a log-normal latency with the given median and 99th
/// percentile, from 0.1 to 100 ms.
fn cdf(median: f64, p99: f64) -> Vec<(f64, f64)> {
    let sigma = (p99 / median).ln() / 2.326;
    (0..=120)
        .map(|i| {
            let x = 10f64.powf(-1.0 + f64::from(i) / 40.0);
            let z = (x.ln() - median.ln()) / (sigma * std::f64::consts::SQRT_2);
            (x, 0.5 * (1.0 + erf(z)))
        })
        .collect()
}

/// The error function, to about seven digits (Abramowitz and Stegun 7.1.26).
fn erf(x: f64) -> f64 {
    let t = 1.0 / (1.0 + 0.327_591_1 * x.abs());
    let y = 1.0
        - (((((1.061_405_429 * t - 1.453_152_027) * t) + 1.421_413_741) * t - 0.284_496_736) * t
            + 0.254_829_592)
            * t
            * (-x * x).exp();
    if x < 0.0 { -y } else { y }
}
