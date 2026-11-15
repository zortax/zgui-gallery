use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::Date;

use super::all_day_lane::{AllDayLaneProps, LANE_H};
use super::planner::Planner;
use super::time::{is_weekend, weekday_short};

/// The row of day names and dates.
pub const DAY_ROW_H: f32 = 52.0;
/// Everything that stays at the top of the grid while the hours scroll under it.
pub const HEAD_H: f32 = DAY_ROW_H + LANE_H;

/// The days' names over their columns, and the all-day lane under them. The corner over the hour
/// labels names the time zone the hours are in.
#[component]
pub fn WeekHead(planner: Planner) -> impl IntoView {
    view! {
        column(
            class = "wcal-head",
            var:--wcal-day-row = {Some(format!("{DAY_ROW_H}px"))},
            var:--wcal-lane = {Some(format!("{LANE_H}px"))}
        ) {
            row(class = "wcal-head__days") {
                column(class = "wcal-corner", a11y:label = "Time zone") {
                    text(class = "wcal-corner__zone") {{move || planner.now.get().zone()}}
                    text(class = "wcal-corner__offset") {{move || planner.now.get().offset()}}
                }
                box(class = "wcal-dayheads") {
                    for day in move || planner.days(), key = |day: &Date| *day {
                        DayHead(planner = planner, day = day)
                    }
                }
            }
            row(class = "wcal-head__lane") {
                box(class = "wcal-lane-label") {"all-day"}
                AllDayLane(planner = planner)
            }
        }
    }
}

/// One day's name and date. Pressing it opens that day on its own.
#[component]
fn DayHead(planner: Planner, day: Date) -> impl IntoView {
    let flag = |on: bool| on.then(|| "true".to_owned());
    view! {
        control(
            class = "wcal-dayhead",
            tabindex = Focus::Sequential,
            a11y:role = {Role::Button},
            a11y:label = {super::time::long_day(day)},
            attr:data-today = move || flag(planner.today() == day),
            attr:data-weekend = {flag(is_weekend(day))},
            on:click = move |_| planner.open_day(day)
        ) {
            text(class = "wcal-dayhead__name") {{weekday_short(day.weekday())}}
            box(class = "wcal-dayhead__num") {{day.day().to_string()}}
        }
    }
}
