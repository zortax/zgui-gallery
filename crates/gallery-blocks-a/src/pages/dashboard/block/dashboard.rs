use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::UnsyncCallback;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::{PERIODS, range_for};
use super::date_range::DateRangePickerProps;
use super::kpi_card::KpiCardProps;
use super::recent_orders::RecentOrdersProps;
use super::revenue_chart::RevenueChartProps;
use super::team_activity::TeamActivityProps;

const CSS: &str = include_str!("block.css");

/// An analytics overview: period tabs and a date range, four KPIs, a revenue chart, the team's
/// activity and a table of recent orders.
#[component]
pub fn DashboardBlock() -> impl IntoView {
    install_stylesheet("block-dashboard", CSS);
    let period = RwSignal::new_local("30d".to_owned());
    let range = RwSignal::new_local(Some(range_for("30d")));
    // Choosing a period moves the date range with it; a hand-picked range leaves the tabs alone.
    let follow = UnsyncCallback::new(move |next: String| range.set(Some(range_for(&next))));

    view! {
        scroll(class = "dash") {
            column(class = "dash__content") {
                row(class = "dash__header") {
                    column(class = "dash__titles") {
                        text(class = "dash__title") {"Dashboard"}
                        text(class = "dash__lead") {
                            "Sales across every storefront, updated hourly."
                        }
                    }
                    row(class = "dash__controls") {
                        Tabs(value = period, on_change = follow, label = "Period") {
                            TabsList {
                                {PERIODS
                                    .iter()
                                    .map(|(id, label)| {
                                        view! { TabsTrigger(value = *id) {{*label}} }.into_view()
                                    })
                                    .collect::<Vec<_>>()}
                            }
                        }
                        DateRangePicker(range = range)
                        Button(
                            variant = ButtonVariant::Outline,
                            size = ButtonSize::Icon,
                            a11y:label = "Download report"
                        ) {
                            Lucide(icon = lucide::DOWNLOAD, size = IconSize::Sm)
                        }
                    }
                }
                box(class = "dash__kpis") {
                    {(0..4)
                        .map(|index| view! { KpiCard(index = index, period = period) }.into_view())
                        .collect::<Vec<_>>()}
                }
                box(class = "dash__middle") {
                    RevenueChart(period = period)
                    TeamActivity()
                }
                RecentOrders()
            }
        }
    }
}
