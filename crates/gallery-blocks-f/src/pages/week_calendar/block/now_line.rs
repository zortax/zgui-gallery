use zgui::prelude::*;
use zgui::{component, view};

use super::planner::{HOUR, Planner, across};

/// The time now: a faint line across every shown day, and a strong one with a dot across today.
/// It moves when the clock does; it is placed with `transform`, so it never costs a layout.
#[component]
pub fn NowLine(planner: Planner) -> impl IntoView {
    let now = move || planner.now.get();
    let col = move || planner.days().iter().position(|day| *day == now().day);
    let shift = move || Some(format!("translateY({}px)", now().minute / 60.0 * HOUR));
    let today = move || col().map(|col| across(col, 0.0, 1.0, planner.days().len()));
    view! {
        box(
            class = "wcal-now",
            attr:data-shown = move || col().map(|_| "true".to_owned()),
            style:transform = shift
        ) {
            box(
                class = "wcal-now__today",
                style:left = move || today().map(|p| p.0),
                style:width = move || today().map(|p| p.1)
            ) {
                box(class = "wcal-now__dot")
            }
        }
    }
}
