//! Every live number has one fixed format, so a value that changes never changes its width by
//! more than its digits, and tabular figures keep the digits the same width too. Numbers and
//! units are apart where they stand in columns, so the units line up.

const KIB: f64 = 1024.0;
const MIB: f64 = KIB * 1024.0;
const GIB: f64 = MIB * 1024.0;

/// A size: `5.78` `GiB`, `778.0` `MiB`, `41.2` `KiB`.
pub fn size(bytes: f64) -> (String, &'static str) {
    if bytes >= GIB * 0.995 {
        (format!("{:.2}", bytes / GIB), "GiB")
    } else if bytes >= MIB * 0.995 {
        (format!("{:.1}", bytes / MIB), "MiB")
    } else {
        (format!("{:.1}", bytes / KIB), "KiB")
    }
}

pub fn size_text(bytes: f64) -> String {
    let (n, unit) = size(bytes);
    format!("{n} {unit}")
}

/// A rate: `843` `KiB/s` below a thousand KiB/s, then `12.4` `MiB/s`.
pub fn rate(bytes_per_second: f64) -> (String, &'static str) {
    let kib = bytes_per_second / KIB;
    if kib < 999.5 {
        (format!("{kib:.0}"), "KiB/s")
    } else {
        (format!("{:.1}", kib / 1024.0), "MiB/s")
    }
}

pub fn rate_text(bytes_per_second: f64) -> String {
    let (n, unit) = rate(bytes_per_second);
    format!("{n} {unit}")
}

/// A limit in KiB/s, without decimals: `512 KiB/s`, `4 MiB/s`.
pub fn limit(kib: f64) -> String {
    if kib >= 1024.0 {
        format!("{:.0} MiB/s", kib / 1024.0)
    } else {
        format!("{kib:.0} KiB/s")
    }
}

/// Time left, always two units with the second zero-padded: `2d 03h`, `1h 04m`, `7m 09s`.
/// `None`, or more than a hundred days, is `∞`.
pub fn eta(seconds: Option<f64>) -> String {
    let Some(s) = seconds.filter(|s| s.is_finite() && *s < 100.0 * 86_400.0) else {
        return "∞".to_owned();
    };
    let s = s.round() as u64;
    if s >= 86_400 {
        format!("{}d {:02}h", s / 86_400, s % 86_400 / 3_600)
    } else if s >= 3_600 {
        format!("{}h {:02}m", s / 3_600, s % 3_600 / 60)
    } else {
        format!("{}m {:02}s", s / 60, s % 60)
    }
}

/// A share from 0 to 1 as a percentage with one decimal. Only what is wholly done reads 100.
pub fn percent(share: f64) -> String {
    let value = (share * 1000.0).floor() / 10.0;
    format!("{value:.1}%")
}

pub fn ratio(value: f64) -> String {
    format!("{value:.2}")
}

/// A count with commas between thousands: `1,479`.
pub fn count(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}
