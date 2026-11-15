use zgui::prelude::*;
use zgui::reactive::Memo;
use zgui::{component, view};

use super::row_facts::RowFacts;

/// The state and the percentage over a thin bar. The bar's fill is scaled rather than resized,
/// and its colour follows the state; the percentage has a slot of fixed width.
#[component]
pub fn ProgressCell(facts: Memo<Option<RowFacts>>) -> impl IntoView {
    let label = move || facts.with(|f| f.as_ref().map(|f| f.label.clone()).unwrap_or_default());
    let percent = move || facts.with(|f| f.as_ref().map(|f| f.percent.clone()).unwrap_or_default());
    let fill = move || {
        let fill = facts.with(|f| f.as_ref().map_or(0, |f| f.fill));
        Some(format!("scaleX({:.3})", f64::from(fill) / 1000.0))
    };

    view! {
        column(class = "xfer-col xfer-progress", attr:data-column = "progress") {
            row(class = "xfer-progress__text") {
                text(class = "xfer-progress__state") {{label}}
                text(class = "xfer-progress__percent") {{percent}}
            }
            box(class = "xfer-bar") {
                box(class = "xfer-bar__fill", style:transform = fill)
            }
        }
    }
}
