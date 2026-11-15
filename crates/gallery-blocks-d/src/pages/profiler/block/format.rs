//! How times and counts are written. Every format has a fixed shape, so a number that changes
//! keeps its width in a tabular slot.

use super::capture::Micros;

/// A duration, in the unit that reads best: `412 µs`, `1.24 ms`, `12.4 ms`, `2.512 s`.
pub fn duration(us: Micros) -> String {
    if us < 10.0 {
        format!("{us:.2} µs")
    } else if us < 1_000.0 {
        format!("{us:.0} µs")
    } else if us < 10_000.0 {
        format!("{:.2} ms", us / 1_000.0)
    } else if us < 1_000_000.0 {
        format!("{:.1} ms", us / 1_000.0)
    } else {
        format!("{:.3} s", us / 1_000_000.0)
    }
}

/// Milliseconds with two decimals and no unit, for table columns that name the unit once.
pub fn millis(us: Micros) -> String {
    format!("{:.2}", us / 1_000.0)
}

/// A point in the capture, to the precision a ruler step of `step` needs.
pub fn instant(us: Micros, step: Micros) -> String {
    if step >= 100_000.0 {
        let decimals = decimals_for(step / 1_000_000.0);
        format!("{:.*} s", decimals, us / 1_000_000.0)
    } else {
        let decimals = decimals_for(step / 1_000.0);
        format!("{:.*} ms", decimals, us / 1_000.0)
    }
}

/// How many decimals a step of `step` units needs to tell neighbouring ticks apart.
fn decimals_for(step: f64) -> usize {
    if step >= 1.0 {
        0
    } else {
        (-step.log10()).ceil().max(0.0) as usize
    }
}

/// `6412` as `6,412`.
pub fn grouped(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

/// A share as a percentage with one decimal.
pub fn percent(part: f64, whole: f64) -> String {
    if whole <= 0.0 {
        return "0.0%".to_owned();
    }
    format!("{:.1}%", part / whole * 100.0)
}
