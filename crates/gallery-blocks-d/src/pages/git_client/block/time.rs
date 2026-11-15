//! Commit times, in minutes since 1970, and the two ways the client writes them.

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
const WEEKDAYS: [&str; 7] = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"];

/// Days since 1970-01-01 of a civil date (Howard Hinnant's algorithm).
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn civil_from_days(z: i64) -> (i64, usize, i64) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(m <= 2), m as usize, d)
}

/// Reads `2026-10-16 18:04`.
pub fn parse(text: &str) -> i64 {
    let n = |range: std::ops::Range<usize>| text[range].parse::<i64>().unwrap_or(0);
    days_from_civil(n(0..4), n(5..7), n(8..10)) * 1440 + n(11..13) * 60 + n(14..16)
}

/// `16 Oct 2026`: the history's date column, the same width for every date.
pub fn short(minutes: i64) -> String {
    let (y, m, d) = civil_from_days(minutes.div_euclid(1440));
    format!("{d:02} {} {y}", MONTHS[m - 1])
}

/// `Fri 16 Oct 2026, 18:04`.
pub fn long(minutes: i64) -> String {
    let days = minutes.div_euclid(1440);
    let of_day = minutes.rem_euclid(1440);
    format!(
        "{} {}, {:02}:{:02}",
        WEEKDAYS[days.rem_euclid(7) as usize],
        short(minutes),
        of_day / 60,
        of_day % 60
    )
}
