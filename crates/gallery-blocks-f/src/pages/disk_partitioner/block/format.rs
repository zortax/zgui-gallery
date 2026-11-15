//! How sizes and times are written. Every form has a fixed number of decimals, so a number that
//! changes keeps its width in tabular figures.

/// A size in binary units with two decimals: `512.00 MiB`, `760.00 GiB`, `1.00 TiB`.
pub fn size(mib: u64) -> String {
    let m = mib as f64;
    if mib < 1024 {
        format!("{m:.2} MiB")
    } else if mib < 1024 * 1024 {
        format!("{:.2} GiB", m / 1024.0)
    } else {
        format!("{:.2} TiB", m / (1024.0 * 1024.0))
    }
}

/// A whole number of MiB with thousands grouped: `56,331 MiB`.
pub fn mib(mib: u64) -> String {
    format!("{} MiB", group(mib))
}

/// Digits grouped in threes: `1,048,576`.
pub fn group(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// A drive's size as it is sold, in decimal units: `1.0 TB`, `64.0 GB`.
pub fn sold(bytes: u64) -> String {
    let b = bytes as f64;
    if b >= 1e12 {
        format!("{:.1} TB", b / 1e12)
    } else {
        format!("{:.1} GB", b / 1e9)
    }
}

/// Seconds as a zero-padded clock: `00:07`.
pub fn clock(seconds: u64) -> String {
    format!("{:02}:{:02}", seconds / 60, seconds % 60)
}

/// What a MiB count typed in a field means: digits, perhaps grouped with commas or spaces.
pub fn parse_mib(text: &str) -> Option<u64> {
    let digits: String = text
        .trim()
        .trim_end_matches("MiB")
        .chars()
        .filter(|c| !matches!(c, ',' | ' ' | '_'))
        .collect();
    if digits.is_empty() || !digits.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}
