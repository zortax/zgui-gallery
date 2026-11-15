use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::{Align, Placement, Side};

use super::all_day_lane::ROW_H;
use super::all_day_lane::ROWS;
use super::planner::{Planner, across};
use super::time::long_day;

/// "+N" under a day whose all-day events stack deeper than the lane shows. It opens the day's
/// whole list in a popover, so the lane keeps its height.
#[component]
pub fn MoreChip(planner: Planner, col: usize, day: Date, count: usize) -> impl IntoView {
    let place = move || across(col, 0.0, 1.0, planner.days().len());
    view! {
        box(
            class = "wcal-more-slot",
            style:left = move || Some(place().0),
            style:width = move || Some(place().1),
            style:top = {Some(format!("{}px", 4.0 + ROWS as f32 * ROW_H))}
        ) {
            Popover {
                PopoverTrigger(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::Xs,
                    class = "wcal-more",
                    a11y:label = {format!("{count} more on {}", long_day(day))}
                ) {
                    {format!("+{count}")}
                }
                PopoverContent(placement = Placement::new(Side::Bottom, Align::Start), class = "wcal-day-list") {
                    DayList(planner = planner, day = day)
                }
            }
        }
    }
}

/// Every all-day event of one day, in the popover. The popover's content is rebuilt each time
/// it opens, so the list is built here from `Copy` values rather than captured.
#[component]
fn DayList(planner: Planner, day: Date) -> impl IntoView {
    let rows = planner.all_day.with_value(|items| {
        items
            .iter()
            .filter(|item| item.covers(day) && planner.is_shown(item.cal))
            .map(|item| {
                view! {
                    row(class = "wcal-day-list__item", attr:data-cal = {Some(item.cal.key().to_owned())}) {
                        box(class = "wcal-day-list__dot")
                        text(class = "wcal-day-list__title") {{item.title.clone()}}
                        text(class = "wcal-day-list__cal") {{item.cal.label()}}
                    }
                }
                .into_view()
            })
            .collect::<Vec<_>>()
    });
    view! {
        text(class = "wcal-day-list__heading") {{long_day(day)}}
        column(class = "wcal-day-list__rows") {{rows}}
    }
}
