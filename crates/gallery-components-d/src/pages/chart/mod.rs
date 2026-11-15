//! The Chart page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::area::ChartAreaProps;
use examples::demo::ChartDemoProps;
use examples::kinds::ChartKindsProps;
use examples::legend::ChartLegendProps;
use examples::line::ChartLineProps;
use examples::live::ChartLiveProps;
use examples::sizes::ChartSizesProps;
use examples::tones::ChartTonesProps;
use examples::tooltip::ChartTooltipsProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const CHART: &[PropDoc] = &[
    prop!(
        "series",
        "Signal<Vec<Series>>",
        "—",
        "The series to draw, as a Vec or a signal. Updating the signal redraws and rescales. Required."
    ),
    prop!(
        "kind",
        "ChartKind",
        "Bar",
        "Bar, Line or Area. Fixed while the chart is mounted."
    ),
    prop!(
        "width",
        "f64",
        "480.0",
        "The chart's width in CSS pixels, including 44px for value labels on the left."
    ),
    prop!(
        "height",
        "f64",
        "240.0",
        "The chart's height in CSS pixels, including 24px at the bottom."
    ),
    prop!(
        "ticks",
        "usize",
        "5",
        "Roughly how many value-axis labels and grid lines to draw."
    ),
    prop!(
        "legend",
        "bool",
        "true",
        "Draws a legend under the plot."
    ),
    prop!(
        "tooltip",
        "bool",
        "true",
        "Shows a tooltip with every series' value at the hovered point."
    ),
    prop!(
        "indicator",
        "ChartIndicator",
        "Dot",
        "The swatch drawn in the tooltip: Dot, Line or Dashed."
    ),
    prop!(
        "label",
        "Option<String>",
        "None",
        "The accessible name of the figure."
    ),
    prop!(
        "node_ref",
        "Option<NodeRef>",
        "None",
        "Binds the chart element."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the chart's own. The root sets data-kind."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
];

const SERIES: &[PropDoc] = &[
    prop!(
        "Series::new(name, points)",
        "Series",
        "tone 1",
        "A named list of Datum values, in the theme's first chart colour."
    ),
    prop!(
        ".toned(tone)",
        "usize",
        "1",
        "Uses --zui-color-chart-{tone}. Tones 1–5, wrapping."
    ),
    prop!(
        "Datum::new(label, value)",
        "Datum",
        "—",
        "A category label and an f64 value."
    ),
    prop!(
        "series.colour_token()",
        "String",
        "—",
        "The series' CSS colour, for custom legends and readouts."
    ),
];

const TOOLTIP: &[PropDoc] = &[
    prop!(
        "label",
        "Option<String>",
        "None",
        "The heading, usually the category."
    ),
    prop!(
        "entries",
        "Vec<ChartEntry>",
        "—",
        "One ChartEntry::new(name, value, tone) per series. Required."
    ),
    prop!("indicator", "ChartIndicator", "Dot", "Dot, Line or Dashed."),
    prop!("hide_label", "bool", "false", "Leaves the heading out."),
    prop!(
        "hide_indicator",
        "bool",
        "false",
        "Leaves the swatches out."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the card's own."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
];

const LEGEND: &[PropDoc] = &[
    prop!(
        "entries",
        "Vec<LegendEntry>",
        "—",
        "One LegendEntry::new(name, tone) per series. Required."
    ),
    prop!(
        "align",
        "LegendAlign",
        "Bottom",
        "Bottom or Top: which side of the plot the legend's spacing is on."
    ),
    prop!(
        "label",
        "String",
        "\"Series\"",
        "The accessible name of the legend."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the legend's own."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
];

const CONTAINER: &[PropDoc] = &[
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the container's own. The container centres the chart and sets small type."
    ),
    prop!(
        "node_ref",
        "Option<NodeRef>",
        "None",
        "Binds the container element."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
    prop!(
        "children",
        "Children",
        "—",
        "A chart, and its legend if drawn separately."
    ),
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["Tab"],
        action: "Moves through the marks in drawing order.",
    },
    KeyDoc {
        keys: &["Shift+Tab"],
        action: "Moves back through the marks.",
    },
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Chart",
            lead = "Bar, line and area charts in the theme's chart colours, with legends and tooltips.",
            trail = vec!["Components", "Data"],
            crates = vec!["zgui-ui::chart"]
        ) {
            Example(files = sources!["examples/demo.rs", "examples/demo.css"]) { ChartDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
            }
            Section(title = "Examples") {
                Example(
                    title = "Line",
                    description = "ChartKind::Line with one series, in a card with a headline figure.",
                    files = sources!["examples/line.rs", "examples/line.css"]
                ) { ChartLine() }
                Example(
                    title = "Area",
                    description = "ChartKind::Area with two series; the tooltip uses the Dashed indicator.",
                    files = sources!["examples/area.rs"]
                ) { ChartArea() }
                Example(
                    title = "Kinds",
                    description = "The same data drawn as bars, a line or an area.",
                    files = sources!["examples/kinds.rs", "examples/kinds.css"]
                ) { ChartKinds() }
                Example(
                    title = "Colours",
                    description = "Five series in the theme's five chart tones, set with `toned`.",
                    files = sources!["examples/tones.rs"]
                ) { ChartTones() }
                Example(
                    title = "Sizes",
                    description = "Sparklines in stat cards: no legend, two ticks, labels hidden with a class.",
                    files = sources!["examples/sizes.rs", "examples/sizes.css"]
                ) { ChartSizes() }
                Example(
                    title = "Tooltip content",
                    description = "ChartTooltipContent on its own, with each indicator and with the label or swatches hidden.",
                    files = sources!["examples/tooltip.rs"]
                ) { ChartTooltips() }
                Example(
                    title = "Legend",
                    description = "legend = false, with a ChartLegendContent above the chart in a ChartContainer.",
                    files = sources!["examples/legend.rs", "examples/legend.css"]
                ) { ChartLegend() }
                Example(
                    title = "Live data",
                    description = "A signal of samples drives the series. The axis rescales as values arrive.",
                    files = sources!["examples/live.rs", "examples/live.css"]
                ) { ChartLive() }
            }
            Section(title = "API reference") {
                PropsTable(props = CHART, caption = "Chart")
                PropsTable(props = SERIES, caption = "Series and Datum")
                PropsTable(props = TOOLTIP, caption = "ChartTooltipContent")
                PropsTable(props = LEGEND, caption = "ChartLegendContent")
                PropsTable(props = CONTAINER, caption = "ChartContainer")
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
                Callout(kind = CalloutKind::Note, title = "Accessibility") {
                    Prose(text = "The chart is a `Figure` named by `label`. Each series is a group, and each bar or point is an image named like \"Desktop, February, 305\". Axes and grid lines are hidden from assistive technology.")
                }
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

let series = vec![
    Series::new("Desktop", vec![Datum::new("Jan", 186.0), Datum::new("Feb", 305.0)]).toned(1),
    Series::new("Mobile", vec![Datum::new("Jan", 80.0), Datum::new("Feb", 200.0)]).toned(2),
];

view! {
    Chart(series = series, kind = ChartKind::Bar, label = "Visitors by device")
}"#;
