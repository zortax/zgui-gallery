//! How a value is written in its cell.

use super::model::{NumberKind, Style};
use super::value::Value;

/// The text a cell shows for `value` in `style`.
pub fn show(value: &Value, style: Style) -> String {
    match value {
        Value::Empty => String::new(),
        Value::Text(text) => text.clone(),
        Value::Error(error) => error.code().to_owned(),
        Value::Number(n) => number(*n, style.kind, style.decimals),
    }
}

pub fn number(n: f64, kind: NumberKind, decimals: u8) -> String {
    let decimals = usize::from(decimals);
    match kind {
        NumberKind::General => general(n),
        NumberKind::Number => grouped(n, decimals),
        NumberKind::Currency => {
            let digits = grouped(n.abs(), decimals);
            if n < 0.0 && digits.bytes().any(|b| b.is_ascii_digit() && b != b'0') {
                format!("-${digits}")
            } else {
                format!("${digits}")
            }
        }
        NumberKind::Percent => format!("{:.*}%", decimals, n * 100.0),
    }
}

/// As few digits as say it, and no more than nine significant ones, which a column of the
/// usual width holds.
fn general(n: f64) -> String {
    if n.fract() == 0.0 && n.abs() < 1e15 {
        return format!("{n:.0}");
    }
    let whole = n.abs().log10().floor().max(0.0) as usize + 1;
    let decimals = 9_usize.saturating_sub(whole);
    let text = format!("{n:.decimals$}");
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

/// `1234567.891` as `1,234,567.89`.
pub fn grouped(n: f64, decimals: usize) -> String {
    let text = format!("{:.*}", decimals, n.abs());
    let (whole, fraction) = text
        .split_once('.')
        .map_or((text.as_str(), None), |(w, f)| (w, Some(f)));
    let mut out = String::with_capacity(text.len() + whole.len() / 3 + 1);
    if n < 0.0 && text.bytes().any(|b| b.is_ascii_digit() && b != b'0') {
        out.push('-');
    }
    for (i, digit) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(digit);
    }
    if let Some(fraction) = fraction {
        out.push('.');
        out.push_str(fraction);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn general_keeps_nine_significant_digits() {
        assert_eq!(
            number(39.925_843_621_3, NumberKind::General, 0),
            "39.9258436"
        );
        assert_eq!(number(0.125, NumberKind::General, 0), "0.125");
        assert_eq!(number(-2.0 / 3.0, NumberKind::General, 0), "-0.66666667");
        assert_eq!(number(1_250.0, NumberKind::General, 0), "1250");
    }
}
