use std::rc::Rc;

use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("frame.css");
const TODAY: Date = Date::clamped(2026, 10, 15);
/// Days already fully booked.
const BOOKED: [Date; 3] = [
    Date::clamped(2026, 10, 20),
    Date::clamped(2026, 10, 21),
    Date::clamped(2026, 10, 27),
];

#[component]
pub fn CalendarAvailable() -> impl IntoView {
    install_stylesheet("example-calendar-frame", CSS);
    // A filter is any rule over a date: here no weekends, nothing booked, nothing in the past
    // and nothing more than thirty days out.
    let open: DateFilter = Rc::new(|date: Date| {
        let weekend = matches!(date.weekday(), Weekday::Saturday | Weekday::Sunday);
        let ahead = date.to_days() - TODAY.to_days();
        !weekend && !BOOKED.contains(&date) && (0..=30).contains(&ahead)
    });

    view! {
        Calendar(
            default_month = TODAY,
            today = TODAY,
            available = open,
            label = "Appointment date",
            class = "calendar-frame"
        )
    }
}
