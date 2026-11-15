use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::Date;

use super::model::Cal;
use super::planner::Planner;
use super::time::{hm, is_weekend, long_day};

/// How many events a day of the month lists before it says how many more it has.
const LISTED: usize = 3;

/// One day of the month: its number, its first few events and how many more there are.
#[component]
pub fn MonthCell(planner: Planner, day: Date) -> impl IntoView {
    let flag = |on: bool| on.then(|| "true".to_owned());
    // All-day events first, then the timed ones by start, each with its time.
    let entries = move || {
        let mut out: Vec<(Cal, String, String)> = planner.all_day.with_value(|items| {
            items
                .iter()
                .filter(|item| item.covers(day) && planner.is_shown(item.cal))
                .map(|item| (item.cal, String::new(), item.title.clone()))
                .collect()
        });
        let mut timed = planner.events.with(|events| {
            events
                .iter()
                .filter(|e| e.day == day && planner.is_shown(e.cal))
                .map(|e| (e.start, e.cal, e.title.clone()))
                .collect::<Vec<_>>()
        });
        timed.sort_by_key(|(start, _, _)| *start);
        out.extend(
            timed
                .into_iter()
                .map(|(start, cal, title)| (cal, hm(start), title)),
        );
        out
    };
    let listed = move || {
        entries()
            .into_iter()
            .take(LISTED)
            .map(|(cal, at, title)| {
                view! {
                    row(class = "wcal-mitem", attr:data-cal = {Some(cal.key().to_owned())}) {
                        box(class = "wcal-mitem__dot")
                        text(class = "wcal-mitem__time") {{at}}
                        text(class = "wcal-mitem__title") {{title}}
                    }
                }
                .into_view()
            })
            .collect::<Vec<_>>()
    };
    let more = move || entries().len().saturating_sub(LISTED);
    let focused = move || planner.focus.get() == day;
    let node = NodeRef::new();
    planner.active_day.track(node, focused);
    let label = move || match entries().len() {
        0 => format!("{}, no events", long_day(day)),
        1 => format!("{}, 1 event", long_day(day)),
        n => format!("{}, {n} events", long_day(day)),
    };

    view! {
        box(
            node_ref = node,
            class = "wcal-mcell",
            a11y:role = {Role::GridCell},
            a11y:label = label,
            a11y:selected = focused,
            attr:data-out = move || flag(day.month() != planner.focus.get().month()),
            attr:data-focus = move || flag(focused()),
            attr:data-today = move || flag(planner.today() == day),
            attr:data-weekend = {flag(is_weekend(day))},
            on:click = move |_| planner.focus.set(day),
            on:double_click = move |_| planner.open_day(day)
        ) {
            box(class = "wcal-mcell__num") {{day.day().to_string()}}
            column(class = "wcal-mcell__items") {{move || listed()}}
            text(
                class = "wcal-mcell__more",
                attr:data-shown = move || flag(more() > 0)
            ) {
                {move || format!("{} more", more())}
            }
        }
    }
}
