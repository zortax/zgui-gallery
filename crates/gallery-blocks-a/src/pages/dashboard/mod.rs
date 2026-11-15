//! The Analytics Dashboard block.

mod block;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use block::dashboard::DashboardBlockProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Analytics Dashboard",
            lead = "KPI cards, a revenue chart in three styles, a date range picker, a team \
                activity feed and a table of recent orders.",
            trail = vec!["Blocks", "Application"],
            wide = true
        ) {
            Example(
                files = sources![
                    "block/dashboard.rs",
                    "block/kpi_card.rs",
                    "block/revenue_chart.rs",
                    "block/date_range.rs",
                    "block/team_activity.rs",
                    "block/recent_orders.rs",
                    "block/data.rs",
                    "block/block.css",
                ],
                center = false,
                padded = false,
                height = "760px"
            ) {
                DashboardBlock()
            }
            Section(title = "Built with") {
                row(class = "doc-row") {
                    PageLink(to = "chart") {"Chart"}
                    PageLink(to = "data-table") {"Data Table"}
                    PageLink(to = "calendar") {"Calendar"}
                    PageLink(to = "popover") {"Popover"}
                    PageLink(to = "tabs") {"Tabs"}
                    PageLink(to = "toggle-group") {"Toggle Group"}
                    PageLink(to = "card") {"Card"}
                    PageLink(to = "badge") {"Badge"}
                    PageLink(to = "avatar") {"Avatar"}
                }
                Prose(text = "The chart is redrawn only when its card's width or the chart type \
                    changes. The card is measured with `NodeRef::observe_content_size` and the \
                    width snapped to 8px.")
            }
        }
    }
}
