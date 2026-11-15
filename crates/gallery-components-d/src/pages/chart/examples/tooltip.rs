use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

/// The card a chart shows on hover is a component of its own, for readouts placed by hand.
#[component]
pub fn ChartTooltips() -> impl IntoView {
    let entries = || {
        vec![
            ChartEntry::new("Desktop", 305.0, "var(--zui-color-chart-1)"),
            ChartEntry::new("Mobile", 200.0, "var(--zui-color-chart-2)"),
        ]
    };

    view! {
        row(class = "doc-row") {
            ChartTooltipContent(label = "February", entries = entries())
            ChartTooltipContent(
                label = "February",
                entries = entries(),
                indicator = ChartIndicator::Line
            )
            ChartTooltipContent(
                label = "February",
                entries = entries(),
                indicator = ChartIndicator::Dashed
            )
            ChartTooltipContent(label = "February", entries = entries(), hide_label = true)
            ChartTooltipContent(label = "February", entries = entries(), hide_indicator = true)
        }
    }
}
