use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::model::Cal;
use super::planner::Planner;

/// The calendars, each with a checkbox in its own colour. Unticking one fades its events out
/// where they are; nothing else on the grid moves.
#[component]
pub fn CalendarList(planner: Planner) -> impl IntoView {
    let rows = Cal::ALL
        .into_iter()
        .map(|cal| view! { CalendarRow(planner = planner, cal = cal) }.into_view())
        .collect::<Vec<_>>();
    view! {
        column(class = "wcal-cals") {
            text(class = "wcal-side__heading") {"Calendars"}
            {rows}
        }
    }
}

#[component]
fn CalendarRow(planner: Planner, cal: Cal) -> impl IntoView {
    let name = NodeRef::new();
    let ticked = Binding::controlled(
        Signal::derive_local(move || {
            if planner.is_shown(cal) {
                Checked::Yes
            } else {
                Checked::No
            }
        }),
        move |_: Checked| planner.toggle_calendar(cal),
    );
    view! {
        // The whole row toggles, as a label would; the box handles its own press and keeps it.
        row(
            class = "wcal-cal",
            attr:data-cal = {Some(cal.key().to_owned())},
            on:click = move |_| planner.toggle_calendar(cal)
        ) {
            Checkbox(
                checked = ticked,
                labelled_by = name,
                class = "wcal-cal__box",
                on:click:stop = move |_| {}
            )
            text(node_ref = name, class = "wcal-cal__name") {{cal.label()}}
            text(class = "wcal-cal__count") {{move || planner.count(cal).to_string()}}
        }
    }
}
