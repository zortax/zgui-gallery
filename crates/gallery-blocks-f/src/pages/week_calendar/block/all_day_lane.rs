use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::Date;

use super::layout::{Bar, stack};
use super::model::AllDay;
use super::more_chip::MoreChipProps;
use super::planner::{Planner, across};
use super::time::is_weekend;

/// Rows of bars the lane shows. Whatever stacks deeper is counted on a "+N" chip in the row
/// under them.
pub const ROWS: usize = 2;
/// One row of the lane.
pub const ROW_H: f32 = 22.0;
/// The lane's height, which never changes: two rows of bars, the chips' row and the padding.
pub const LANE_H: f32 = 4.0 + ROWS as f32 * ROW_H + 18.0 + 4.0;

/// All-day events as bars across the days they take. The lane is always the same height, so
/// however many events a day has, the hours below never move: a day with more than fits shows a
/// "+N" chip that opens the whole list.
#[component]
pub fn AllDayLane(planner: Planner) -> impl IntoView {
    let bars = move || {
        let days = planner.days();
        planner.all_day.with_value(|items| stack(items, &days))
    };
    // Per shown day: how many events of shown calendars are stacked too deep to see.
    let hidden = move || {
        let days = planner.days();
        let deep = bars();
        planner.all_day.with_value(|items| {
            days.iter()
                .enumerate()
                .filter_map(|(col, day)| {
                    let count = deep
                        .iter()
                        .filter(|bar| bar.row >= ROWS && bar.first <= col && col <= bar.last)
                        .filter_map(|bar| items.iter().find(|item| item.id == bar.id))
                        .filter(|item| planner.is_shown(item.cal))
                        .count();
                    (count > 0).then_some((col, *day, count))
                })
                .collect::<Vec<_>>()
        })
    };

    // The bars in the rows on show, each with its event.
    let shown_bars = move || {
        let bars = bars();
        planner.all_day.with_value(|items| {
            bars.into_iter()
                .filter(|bar| bar.row < ROWS)
                .filter_map(|bar| {
                    let item = items.iter().find(|item| item.id == bar.id)?;
                    Some((bar, item.clone()))
                })
                .collect::<Vec<_>>()
        })
    };

    view! {
        box(class = "wcal-lane", a11y:label = "All-day events") {
            box(class = "wcal-lane__cols") {
                for day in move || planner.days(), key = |day: &Date| *day {
                    box(class = "wcal-lane__col", attr:data-weekend = {is_weekend(day).then(|| "true".to_owned())})
                }
            }
            for entry in move || shown_bars(), key = |entry: &(Bar, AllDay)| entry.0 {
                LaneBar(planner = planner, bar = entry.0, item = entry.1)
            }
            for entry in move || hidden(), key = |entry: &(usize, Date, usize)| *entry {
                MoreChip(planner = planner, col = entry.0, day = entry.1, count = entry.2)
            }
        }
    }
}

/// One all-day event, across the days it takes.
#[component]
fn LaneBar(planner: Planner, bar: Bar, item: AllDay) -> impl IntoView {
    let cal = item.cal;
    let days = move || planner.days().len();
    let span = move || across(bar.first, 0.0, (bar.last - bar.first + 1) as f32, days());
    view! {
        box(
            class = "wcal-bar",
            attr:data-cal = {Some(cal.key().to_owned())},
            attr:data-hidden = move || (!planner.is_shown(cal)).then(|| "true".to_owned()),
            style:left = move || Some(span().0),
            style:width = move || Some(span().1),
            style:top = {Some(format!("{}px", 4.0 + bar.row as f32 * ROW_H))},
            a11y:label = {item.title.clone()},
            a11y:hidden = move || !planner.is_shown(cal)
        ) {
            box(class = "wcal-bar__fill") {
                text(class = "wcal-bar__title") {{item.title}}
            }
        }
    }
}
