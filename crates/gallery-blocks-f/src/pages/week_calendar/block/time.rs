//! Times and dates as the calendar writes them: a 24-hour clock with zero-padded hours, so a
//! time is always five characters wide.

use zgui_ui::prelude::{Date, Weekday};

/// Every time the grid hands out is a multiple of this many minutes.
pub const SNAP: u16 = 15;

/// The nearest snapped minute to `minute`, inside the day.
pub fn snap(minute: f32) -> u16 {
    let step = f32::from(SNAP);
    ((minute / step).round() * step).clamp(0.0, 1440.0) as u16
}

/// The snapped minute at or before `minute`.
pub fn snap_down(minute: f32) -> u16 {
    let step = f32::from(SNAP);
    ((minute / step).floor() * step).clamp(0.0, 1440.0) as u16
}

/// `09:30`.
pub fn hm(minute: u16) -> String {
    format!("{:02}:{:02}", minute / 60, minute % 60)
}

/// `09:30 – 10:15`.
pub fn span(start: u16, end: u16) -> String {
    format!("{} – {}", hm(start), hm(end))
}

/// `45 min`, `1 h`, `1 h 15 min`.
pub fn length(minutes: u16) -> String {
    match (minutes / 60, minutes % 60) {
        (0, m) => format!("{m} min"),
        (h, 0) => format!("{h} h"),
        (h, m) => format!("{h} h {m} min"),
    }
}

/// Reads what someone typed as a time: `9`, `9:30`, `09.30`, `930` or `0930`.
pub fn parse_hm(text: &str) -> Option<u16> {
    let text = text.trim();
    let (h, m) = match text.split_once([':', '.']) {
        Some((h, m)) => (h.parse::<u16>().ok()?, m.parse::<u16>().ok()?),
        None if text.len() > 2 && text.is_ascii() => {
            let (h, m) = text.split_at(text.len() - 2);
            (h.parse().ok()?, m.parse().ok()?)
        }
        None => (text.parse().ok()?, 0),
    };
    // `24:00` is midnight at the end of the day, which an event may end on.
    ((h < 24 && m < 60) || (h == 24 && m == 0)).then_some(h * 60 + m)
}

pub const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

pub fn month_name(date: Date) -> &'static str {
    MONTHS[usize::from(date.month()) - 1]
}

pub fn month_short(date: Date) -> &'static str {
    &month_name(date)[..3]
}

pub fn weekday_short(day: Weekday) -> &'static str {
    ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"][day.index()]
}

pub fn weekday_name(day: Weekday) -> &'static str {
    [
        "Monday",
        "Tuesday",
        "Wednesday",
        "Thursday",
        "Friday",
        "Saturday",
        "Sunday",
    ][day.index()]
}

/// The Monday of the week `date` is in.
pub fn monday_of(date: Date) -> Date {
    date.add_days(-(date.weekday().index() as i32))
}

pub fn is_weekend(date: Date) -> bool {
    date.weekday().index() >= 5
}

/// The ISO 8601 week number: weeks start on Monday, and week 1 holds the year's first Thursday.
pub fn iso_week(date: Date) -> u32 {
    let thursday = monday_of(date).add_days(3);
    let first = Date::clamped(thursday.year(), 1, 1);
    ((thursday.to_days() - first.to_days()) / 7 + 1) as u32
}

/// `Tuesday, 13 October`.
pub fn long_day(date: Date) -> String {
    format!(
        "{}, {} {}",
        weekday_name(date.weekday()),
        date.day(),
        month_name(date)
    )
}

/// `12 – 18 October 2026`, `28 September – 4 October 2026`, `29 Dec 2026 – 4 Jan 2027`.
pub fn week_title(first: Date, last: Date) -> String {
    if first.year() != last.year() {
        format!(
            "{} {} {} – {} {} {}",
            first.day(),
            month_short(first),
            first.year(),
            last.day(),
            month_short(last),
            last.year()
        )
    } else if first.month() != last.month() {
        format!(
            "{} {} – {} {} {}",
            first.day(),
            month_name(first),
            last.day(),
            month_name(last),
            last.year()
        )
    } else {
        format!(
            "{} – {} {} {}",
            first.day(),
            last.day(),
            month_name(last),
            last.year()
        )
    }
}
