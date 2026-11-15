//! The Calendar page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::available::CalendarAvailableProps;
use examples::controlled::CalendarControlledProps;
use examples::demo::CalendarDemoProps;
use examples::disabled::CalendarDisabledProps;
use examples::locale::CalendarLocaleProps;
use examples::months::CalendarMonthsProps;
use examples::range::CalendarRangeProps;
use examples::signal::CalendarSignalProps;
use examples::styled::CalendarStyledProps;
use examples::uncontrolled::CalendarUncontrolledProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const PROPS: &[PropDoc] = &[
    prop!(
        "value",
        "Binding<Option<Date>>",
        "Unbound",
        "The selected day in Single mode, when controlled. An RwSignal binds both ways; Binding::controlled(read, write) can accept or reject each press."
    ),
    prop!(
        "default_value",
        "Option<Date>",
        "None",
        "The initial day when uncontrolled."
    ),
    prop!(
        "on_change",
        "Option<UnsyncCallback<Option<Date>>>",
        "None",
        "Called with the new day, or None when the selected day is pressed again."
    ),
    prop!(
        "mode",
        "CalendarMode",
        "Single",
        "Single selects one day; Range selects a span with two presses."
    ),
    prop!(
        "range",
        "Binding<Option<DateRange>>",
        "Unbound",
        "The selected span in Range mode, when controlled."
    ),
    prop!(
        "default_range",
        "Option<DateRange>",
        "None",
        "The initial span when uncontrolled."
    ),
    prop!(
        "on_range_change",
        "Option<UnsyncCallback<Option<DateRange>>>",
        "None",
        "Called with the new span after each press in Range mode."
    ),
    prop!(
        "months",
        "usize",
        "1",
        "Number of months shown side by side. Zero counts as one."
    ),
    prop!(
        "default_month",
        "Option<Date>",
        "None",
        "The first month shown. Defaults to the selected day's month, then today's."
    ),
    prop!(
        "today",
        "Option<Date>",
        "None",
        "The day marked as today. The calendar reads no clock, so pass it in."
    ),
    prop!(
        "available",
        "Option<DateFilter>",
        "None",
        "Which days can be selected: Rc<dyn Fn(Date) -> bool>. All days by default."
    ),
    prop!(
        "disabled",
        "Signal<bool>",
        "false",
        "Dims the calendar and ignores input."
    ),
    prop!(
        "label",
        "Option<String>",
        "None",
        "Accessible name of the calendar and each month grid."
    ),
    prop!(
        "node_ref",
        "Option<NodeRef>",
        "None",
        "Binds the calendar element."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the calendar's own (zui-calendar). Set --zui-calendar-cell to resize the days."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes and listeners."),
];

const DATE_PROPS: &[PropDoc] = &[
    prop!(
        "Date::new(y, m, d)",
        "const fn -> Option<Date>",
        "—",
        "A date, or None when it does not exist (30 February)."
    ),
    prop!(
        "Date::clamped(y, m, d)",
        "const fn -> Date",
        "—",
        "A date with the day clamped into the month; usable in a const."
    ),
    prop!(
        "Date::from_iso · to_iso",
        "&str ↔ String",
        "—",
        "Reads and writes YYYY-MM-DD. Display prints the same."
    ),
    prop!(
        "add_days · add_months · add_years",
        "fn(self, i32) -> Date",
        "—",
        "Calendar arithmetic; months clamp the day (31 January + 1 month is 28 or 29 February)."
    ),
    prop!(
        "year · month · day · weekday",
        "fn(self)",
        "—",
        "The parts. weekday() is a Weekday."
    ),
    prop!(
        "to_days · from_days",
        "i64 ↔ Date",
        "—",
        "Days since 1970-01-01, for differences and comparisons."
    ),
    prop!(
        "DateRange { from, to }",
        "struct",
        "—",
        "A start day and, after the second press, an end day. between(a, b) orders the ends. Also is_settled() and contains(date)."
    ),
    prop!(
        "Locale",
        "struct",
        "english()",
        "Month and weekday names and the first day of the week. Locale::provide(…) sets it for all descendants."
    ),
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["Tab"],
        action: "Moves between the month buttons and the grid. The grid is a single tab stop.",
    },
    KeyDoc {
        keys: &["←", "→"],
        action: "Moves one day back or forward.",
    },
    KeyDoc {
        keys: &["↑", "↓"],
        action: "Moves one week back or forward.",
    },
    KeyDoc {
        keys: &["Home", "End"],
        action: "Moves to the first or last day of the week.",
    },
    KeyDoc {
        keys: &["PageUp", "PageDown"],
        action: "Moves one month back or forward.",
    },
    KeyDoc {
        keys: &["Shift+PageUp", "Shift+PageDown"],
        action: "Moves one year back or forward.",
    },
    KeyDoc {
        keys: &["Enter", "Space"],
        action: "Selects the focused day, or one end of the range in Range mode.",
    },
];

#[component]
fn Page() -> impl IntoView {
    crate::pages::preview::install();
    view! {
        DocPage(
            title = "Calendar",
            lead = "A month grid for selecting a day or a range of days.",
            trail = vec!["Components", "Forms"],
            crates = vec!["zgui-ui::calendar"]
        ) {
            Example(min_height = "400px", files = sources!["examples/demo.rs", "examples/demo.css"]) { CalendarDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
            }
            Section(title = "Examples") {
                Example(title = "Date range", description = "`CalendarMode::Range` across two months. The first press sets check-in, the second check-out, and a third starts over.", files = sources!["examples/range.rs", "examples/range.css"]) {
                    CalendarRange()
                }
                Example(title = "Available days", description = "`available` takes any predicate over a date. Here it excludes weekends, booked days and anything past the next 30 days.", files = sources!["examples/available.rs", "examples/frame.css"]) {
                    CalendarAvailable()
                }
                Example(title = "Several months", description = "`months` shows several months side by side, starting at `default_month`.", files = sources!["examples/months.rs", "examples/frame.css"]) {
                    CalendarMonths()
                }
                Example(title = "Disabled", files = sources!["examples/disabled.rs", "examples/frame.css"]) {
                    CalendarDisabled()
                }
                Example(title = "Locale", description = "`Locale::provide` sets the month and weekday names and the first day of the week.", files = sources!["examples/locale.rs", "examples/frame.css"]) {
                    CalendarLocale()
                }
                Example(title = "Uncontrolled", description = "Starts from `default_value`. `on_change` reports each press, including `None` when the selected day is pressed again.", files = sources!["examples/uncontrolled.rs", "examples/state.css"]) {
                    CalendarUncontrolled()
                }
                Example(title = "Shared signal", description = "Shortcut buttons and the calendar write the same `RwSignal<Option<Date>>`.", files = sources!["examples/signal.rs", "examples/state.css"]) {
                    CalendarSignal()
                }
                Example(title = "Controlled range", description = "`Binding::controlled` on `range` rejects stays longer than seven nights.", files = sources!["examples/controlled.rs", "examples/state.css"]) {
                    CalendarControlled()
                }
                Example(title = "Custom styles", description = "Larger cells, a ringed today and a range with pill-shaped ends.", files = sources!["examples/styled.rs", "examples/styled.css"]) {
                    CalendarStyled()
                }
            }
            Section(title = "API reference") {
                PropsTable(props = PROPS, caption = "Calendar")
                PropsTable(props = DATE_PROPS, caption = "Date, DateRange and Locale")
                Callout(kind = CalloutKind::Note, title = "Visible month") {
                    Prose(text = "The first visible month is set when the calendar is built. Writing a date in another month to a bound signal selects it without changing the view. To jump to a month, rebuild the calendar with a new `default_month`.")
                }
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
                Callout(kind = CalloutKind::Note, title = "Accessibility") {
                    Prose(text = "Each month is a grid of weeks. Days are announced with their full date (Thursday 15 October 2026), the month heading is a live region, and unavailable days are reported as disabled.")
                }
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

let arrival = RwSignal::new_local(Date::new(2026, 10, 22));

view! {
    Calendar(value = arrival, today = Date::clamped(2026, 10, 15), label = "Arrival")
}"#;
