use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::LocalStorage;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::revenue;

/// Revenue against the year before, drawn as bars, a line or an area.
#[component]
pub fn RevenueChart(#[prop(into)] period: Signal<String, LocalStorage>) -> impl IntoView {
    let kind = RwSignal::new_local(vec!["bar".to_owned()]);
    let series = Signal::derive_local(move || revenue(&period.get()));
    let chosen = Signal::derive_local(move || match kind.get().first().map(String::as_str) {
        Some("line") => ChartKind::Line,
        Some("area") => ChartKind::Area,
        _ => ChartKind::Bar,
    });

    view! {
        Card(class = "dash-chart") {
            CardHeader {
                CardTitle {"Revenue"}
                CardDescription {"In thousands of dollars, against the same period last year."}
                CardAction {
                    ToggleGroup(
                        value = kind,
                        variant = ToggleVariant::Outline,
                        size = ToggleSize::Sm,
                        label = "Chart type"
                    ) {
                        ToggleGroupItem(value = "bar", label = "Bars") {
                            Lucide(icon = lucide::CHART_COLUMN, size = IconSize::Sm)
                        }
                        ToggleGroupItem(value = "line", label = "Line") {
                            Lucide(icon = lucide::CHART_LINE, size = IconSize::Sm)
                        }
                        ToggleGroupItem(value = "area", label = "Area") {
                            Lucide(icon = lucide::CHART_AREA, size = IconSize::Sm)
                        }
                    }
                }
            }
            CardContent {
                FittedChart(series = series, kind = chosen)
            }
        }
    }
}

/// A chart as wide as the box it is in.
///
/// `Chart` draws at a fixed size, so this measures its own box and draws the chart again
/// when the width changes by more than a few pixels or the chart type changes.
#[component]
fn FittedChart(
    series: Signal<Vec<Series>, LocalStorage>,
    #[prop(into)] kind: Signal<ChartKind, LocalStorage>,
) -> impl IntoView {
    let frame = NodeRef::new();
    let measured = frame.observe_content_size();
    // The width to draw at, snapped to 8px so dragging a window edge redraws a few times rather
    // than every frame, and nothing at all until the box has been laid out.
    let shape = move || {
        let scale = if frame.scale() > 0.0 {
            frame.scale()
        } else {
            1.0
        };
        let width = ((measured.get().width.0 / scale) / 8.0).floor() as u32 * 8;
        (width >= 200)
            .then(|| (width, kind.get()))
            .into_iter()
            .collect::<Vec<_>>()
    };

    view! {
        box(node_ref = frame, class = "dash-chart__frame") {
            for drawn in move || shape(), key = |at: &(u32, ChartKind)| (at.0, at.1.name()) {
                Chart(
                    series = series,
                    kind = drawn.1,
                    width = f64::from(drawn.0),
                    height = 240.0,
                    label = "Revenue, this year and last"
                )
            }
        }
    }
}
