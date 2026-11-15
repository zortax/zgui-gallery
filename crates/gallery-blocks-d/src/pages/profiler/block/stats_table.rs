use zgui::prelude::*;
use zgui::{component, view};

use super::data::FUNCS;
use super::session::Session;
use super::stats_head::StatsHeadProps;
use super::stats_row::{ROW, StatsRowProps};

/// Every function's count, total, self, mean and longest time over the frames in scope,
/// sortable by any column.
///
/// The rows are the same set whatever the scope, each placed by `translateY` from its index in
/// the sort, so sorting slides them into their new places instead of rebuilding the list.
#[component]
pub fn StatsTable(session: Session) -> impl IntoView {
    let self_total = Memo::new(move |_| {
        session
            .stats
            .with(|rows| rows.iter().map(|r| r.self_time).sum::<f64>())
    });
    let rows = (0..FUNCS.len())
        .map(|func| {
            view! { StatsRow(session = session, func = func as u16, self_total = self_total) }
                .into_view()
        })
        .collect::<Vec<_>>();

    view! {
        column(class = "prof-stats", a11y:role = {Role::Table}, a11y:label = "Statistics per function") {
            StatsHead(session = session)
            box(class = "prof-stats__body") {
                box(class = "prof-stats__rows", style:height = format!("{}px", ROW * FUNCS.len() as f64)) {
                    {rows}
                }
            }
        }
    }
}
