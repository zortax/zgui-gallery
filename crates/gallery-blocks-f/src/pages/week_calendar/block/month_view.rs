use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::Date;

use super::keys::on_month_key;
use super::model::View;
use super::month_cell::MonthCellProps;
use super::planner::Planner;
use super::time::{monday_of, weekday_short};

/// The month as six weeks of days, always six, so stepping from a five-week month to a six-week
/// one never changes the rows' height. Pressing a day focuses it; a double press opens it.
///
/// The month is one stop for Tab while it is on show. It keeps the focus while the arrow keys
/// walk the days, and names the focused day to a screen reader.
#[component]
pub fn MonthView(planner: Planner) -> impl IntoView {
    let days = move || {
        let first = monday_of(planner.focus.get().first_of_month());
        (0..42).map(|d| first.add_days(d)).collect::<Vec<_>>()
    };
    let names = (0..7)
        .map(|d| {
            let day = monday_of(planner.focus.get_untracked())
                .add_days(d)
                .weekday();
            view! { text(class = "wcal-month__name") {{weekday_short(day)}} }.into_view()
        })
        .collect::<Vec<_>>();
    let active = move || planner.view.get() == View::Month;
    let grid = NodeRef::new();
    view! {
        column(
            class = "wcal-month",
            attr:data-active = move || active().then(|| "true".to_owned())
        ) {
            box(class = "wcal-month__names", a11y:hidden = true) {{names}}
            box(
                node_ref = grid,
                class = "wcal-month__grid",
                tabindex = move || if active() { Focus::Sequential } else { Focus::Programmatic },
                a11y:role = {Role::Grid},
                a11y:label = "Month",
                a11y:description = "Arrows move between days, Page Up and Page Down between months, Enter opens the day",
                a11y:active_descendant = move || planner.active_day.id(),
                on:pointer_down = move |ev| {
                    // A press on a day keeps the focus on the month, so the keys reach it.
                    ev.prevent_default();
                    grid.focus();
                },
                on:key_down = move |ev| on_month_key(planner, ev)
            ) {
                for day in move || days(), key = |day: &Date| *day {
                    MonthCell(planner = planner, day = day)
                }
            }
        }
    }
}
