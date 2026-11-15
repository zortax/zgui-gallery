//! Every live number has one fixed format, so a value that changes never changes its width
//! by more than its digits, and tabular figures keep the digits the same width too.

/// A percentage with one decimal: `7.4`, `23.0`.
pub fn percent(value: f64) -> String {
    format!("{value:.1}")
}

/// Resident memory, split into number and unit so the units line up in a column.
pub fn memory(mib: f64) -> (String, &'static str) {
    if mib >= 1024.0 {
        (format!("{:.2}", mib / 1024.0), "GiB")
    } else {
        (format!("{mib:.1}"), "MiB")
    }
}

/// Resident memory as one string: `742.0 MiB`, `1.85 GiB`.
pub fn memory_text(mib: f64) -> String {
    let (value, unit) = memory(mib);
    format!("{value} {unit}")
}

/// Gibibytes with two decimals.
pub fn gib(value: f64) -> String {
    format!("{value:.2} GiB")
}

/// A network rate: `86.4 KiB/s`, `1.24 MiB/s`. Switching at 1000 rather than 1024 keeps it
/// to at most three digits before the point.
pub fn rate(kib: f64) -> String {
    if kib >= 1000.0 {
        format!("{:.2} MiB/s", kib / 1024.0)
    } else {
        format!("{kib:.1} KiB/s")
    }
}

/// A disk size in decimal units, as disk makers count: `61.9 GB`, `3.71 TB`.
pub fn size(gb: f64) -> String {
    if gb >= 1000.0 {
        format!("{:.2} TB", gb / 1000.0)
    } else {
        format!("{gb:.1} GB")
    }
}

/// A disk rate with one decimal.
pub fn mbps(value: f64) -> String {
    format!("{value:.1} MB/s")
}

/// Days, then a zero-padded clock: `3 d 04:12:55`.
pub fn uptime(seconds: u64) -> String {
    let (days, rest) = (seconds / 86_400, seconds % 86_400);
    format!(
        "{days} d {:02}:{:02}:{:02}",
        rest / 3_600,
        rest % 3_600 / 60,
        rest % 60
    )
}

/// CPU time as hours, minutes and seconds: `0:04:12`, `12:30:05`.
pub fn cpu_time(seconds: f64) -> String {
    let s = seconds as u64;
    format!("{}:{:02}:{:02}", s / 3_600, s % 3_600 / 60, s % 60)
}

/// The smallest round scale at or above `peak`, in KiB/s, so a graph's ceiling only changes
/// in whole steps: 64 KiB/s, 128 KiB/s, … 1 MiB/s, 2 MiB/s, …
pub fn rate_scale(peak: f64) -> f64 {
    let mut scale = 64.0;
    while scale < peak {
        scale *= 2.0;
    }
    scale
}

/// A scale's label, without decimals: `512 KiB/s`, `4 MiB/s`.
pub fn scale_label(kib: f64) -> String {
    if kib >= 1024.0 {
        format!("{:.0} MiB/s", kib / 1024.0)
    } else {
        format!("{kib:.0} KiB/s")
    }
}
