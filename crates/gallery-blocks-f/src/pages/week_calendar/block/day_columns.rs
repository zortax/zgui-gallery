use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::Date;

use super::planner::{HOUR, Planner};
use super::time::is_weekend;

/// The paper the events are laid on: one column per day, weekends shaded and today tinted, and
/// a line at every hour and a fainter one at every half hour.
#[component]
pub fn DayColumns(planner: Planner) -> impl IntoView {
    let flag = |on: bool| on.then(|| "true".to_owned());
    let lines = (1..48u16)
        .map(|half| {
            view! {
                box(
                    class = "wcal-line",
                    attr:data-half = {flag(half % 2 == 1)},
                    style:top = {Some(format!("{}px", f32::from(half) * HOUR / 2.0))}
                )
            }
            .into_view()
        })
        .collect::<Vec<_>>();

    view! {
        box(class = "wcal-cols") {
            for day in move || planner.days(), key = |day: &Date| *day {
                box(
                    class = "wcal-col",
                    attr:data-weekend = {flag(is_weekend(day))},
                    attr:data-today = move || flag(planner.today() == day)
                )
            }
        }
        box(class = "wcal-lines") {{lines}}
    }
}
