//! How sizes, dates, counts and times read. Every format has a fixed shape, so a number that
//! changes keeps its width in tabular figures.

use super::files::Stamp;

/// The moment the block calls now: Saturday, 17 October 2026, 11:20.
pub const NOW: Stamp = Stamp {
    year: 2026,
    month: 10,
    day: 17,
    hour: 11,
    minute: 20,
};

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// A size as a file manager writes it, in SI units with one decimal: `18.4 kB`, `7.2 MB`.
pub fn size(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["kB", "MB", "GB", "TB"];
    if bytes < 1_000 {
        return format!("{bytes} bytes");
    }
    let mut value = bytes as f64 / 1_000.0;
    let mut unit = 0;
    while value >= 999.95 && unit < UNITS.len() - 1 {
        value /= 1_000.0;
        unit += 1;
    }
    format!("{value:.1} {}", UNITS[unit])
}

pub fn items(count: usize) -> String {
    match count {
        0 => "Empty".to_owned(),
        1 => "1 item".to_owned(),
        n => format!("{n} items"),
    }
}

/// A count with thousands separators: `1,204`.
pub fn thousands(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

/// Days since 1 January 1970, for "yesterday".
fn days(stamp: Stamp) -> i64 {
    let (y, m, d) = (
        i64::from(stamp.year),
        i64::from(stamp.month),
        i64::from(stamp.day),
    );
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn short_month(stamp: Stamp) -> &'static str {
    MONTHS[usize::from(stamp.month) - 1]
}

/// The Modified column: the time today, "Yesterday", the day this year, or the full date.
pub fn modified(stamp: Stamp) -> String {
    match days(NOW) - days(stamp) {
        0 => format!("{:02}:{:02}", stamp.hour, stamp.minute),
        1 => "Yesterday".to_owned(),
        _ if stamp.year == NOW.year => format!("{} {}", stamp.day, short_month(stamp)),
        _ => format!("{} {} {}", stamp.day, short_month(stamp), stamp.year),
    }
}

/// The preview's date, to the minute: `16 Oct 2026, 18:03`.
pub fn long_date(stamp: Stamp) -> String {
    format!(
        "{} {} {}, {:02}:{:02}",
        stamp.day,
        short_month(stamp),
        stamp.year,
        stamp.hour,
        stamp.minute
    )
}

/// What a copy has left, as Files words it.
pub fn time_left(seconds: f64) -> String {
    let seconds = seconds.round() as u64;
    match seconds {
        0..=9 => "Less than 10 seconds left".to_owned(),
        10..=59 => format!("About {} seconds left", seconds.div_ceil(5) * 5),
        60..=89 => "About a minute left".to_owned(),
        _ => format!("About {} minutes left", (seconds + 30) / 60),
    }
}
