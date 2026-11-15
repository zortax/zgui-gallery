use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::model::View;
use super::planner::{Planner, days_of};

/// The month around the focused day, with the days on screen marked as a span. Pressing a day
/// shows it: its week, its day or its month, whichever view is open.
#[component]
pub fn MiniMonth(planner: Planner) -> impl IntoView {
    // `Calendar` follows its own month buttons and the keyboard, and opens on `default_month`.
    // When the header or the grid steps into another month, the calendar is built again on that
    // month. A day picked in the calendar itself is already on show there, so picking it does not
    // rebuild the calendar, and a keyboard user's focus stays in it.
    let built = StoredValue::new_local(planner.focus.get_untracked().first_of_month());
    let picked = StoredValue::new_local(false);
    let months = move || {
        let month = planner.focus.get().first_of_month();
        if !picked.get_value() {
            built.set_value(month);
        }
        picked.set_value(false);
        vec![built.get_value()]
    };
    view! {
        box(class = "wcal-mini") {
            for month in move || months(), key = |month: &Date| *month {
                MonthPicker(planner = planner, month = month, picked = picked)
            }
        }
    }
}

#[component]
fn MonthPicker(
    planner: Planner,
    month: Date,
    picked: StoredValue<bool, LocalStorage>,
) -> impl IntoView {
    // The span is the days on screen; the calendar only ever proposes a new one, and the press
    // that proposed it names the day to go to.
    let shown = Binding::controlled(
        Signal::derive_local(move || {
            let focus = planner.focus.get();
            let days = match planner.view.get() {
                View::Month => vec![focus.first_of_month(), focus.last_of_month()],
                view => days_of(view, focus),
            };
            Some(DateRange::between(days[0], days[days.len() - 1]))
        }),
        move |span: Option<DateRange>| {
            if let Some(span) = span {
                let focus = planner.focus.get_untracked();
                picked.set_value(span.from.first_of_month() != focus.first_of_month());
                planner.focus.set(span.from);
            }
        },
    );
    view! {
        Calendar(
            mode = CalendarMode::Range,
            range = shown,
            default_month = month,
            today = {planner.now.get_untracked().day},
            label = "Go to date",
            class = "wcal-mini__calendar"
        )
    }
}
