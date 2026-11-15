use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::value::grouped;
use super::workbench::Workbench;

/// "1,204 rows · 412 ms", or how long the statement in flight has been running.
///
/// Both faces share one stacked cell sized in `ch` for the longest answer — "10,000 rows ·
/// 1,500 ms" — in tabular figures, so the export button beside it never moves.
#[component]
pub fn ResultSummary(bench: Workbench) -> impl IntoView {
    let runner = bench.runner;
    let on = |yes: bool| yes.then(|| "true".to_owned());
    let done = move || {
        runner.summary.get().map_or_else(
            || "No result".to_owned(),
            |(rows, ms)| {
                let noun = if rows == 1 { "row" } else { "rows" };
                format!("{} {noun} · {} ms", grouped(rows), grouped(ms as usize))
            },
        )
    };
    let elapsed = move || format!("Running · {:.1} s", runner.elapsed.get() as f64 / 1000.0);

    view! {
        box(class = "sqlw-swap sqlw-summary", a11y:role = {Role::Status}) {
            text(class = "sqlw-swap__face sqlw-summary__done", attr:data-on = move || on(!runner.is_running())) {{done}}
            row(class = "sqlw-swap__face sqlw-summary__busy", attr:data-on = move || on(runner.is_running())) {
                Spinner(label = "Running", class = "sqlw-summary__spinner")
                text {{elapsed}}
            }
        }
    }
}
