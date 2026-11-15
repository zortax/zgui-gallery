use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("frame.css");

/// German names, with the week starting on Monday.
const GERMAN: Locale = Locale {
    first_day: Weekday::Monday,
    months: [
        "Januar",
        "Februar",
        "März",
        "April",
        "Mai",
        "Juni",
        "Juli",
        "August",
        "September",
        "Oktober",
        "November",
        "Dezember",
    ],
    weekdays: [
        "Montag",
        "Dienstag",
        "Mittwoch",
        "Donnerstag",
        "Freitag",
        "Samstag",
        "Sonntag",
    ],
    weekdays_short: ["Mo", "Di", "Mi", "Do", "Fr", "Sa", "So"],
};

#[component]
pub fn CalendarLocale() -> impl IntoView {
    install_stylesheet("example-calendar-frame", CSS);
    // A locale is a context: every calendar and date picker below this component uses it.
    Locale::provide(GERMAN);

    view! {
        Calendar(
            default_value = Date::clamped(2026, 10, 3),
            today = Date::clamped(2026, 10, 15),
            label = "Datum",
            class = "calendar-frame"
        )
    }
}
