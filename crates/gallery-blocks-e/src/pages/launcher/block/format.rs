/// `14:32`, from seconds since midnight.
pub fn time_of_day(seconds: u32) -> String {
    format!("{:02}:{:02}", seconds / 3_600, seconds / 60 % 60)
}

/// `Just now`, `6 min`, `2 h`, `Yesterday`, `3 days`: how long ago something was copied.
pub fn age(minutes: u32) -> String {
    match minutes {
        0 => "Just now".to_owned(),
        1..=59 => format!("{minutes} min"),
        60..=1_439 => format!("{} h", minutes / 60),
        1_440..=2_879 => "Yesterday".to_owned(),
        _ => format!("{} days", minutes / 1_440),
    }
}

/// Whether a number is too large or too small to write out in full, and is written in
/// scientific notation instead.
fn extreme(value: f64) -> bool {
    value != 0.0 && !(1e-4..1e15).contains(&value.abs())
}

/// A number as the calculator shows it: thousands grouped, at most four decimals, and a
/// real minus sign. An extreme one is written `3e20`.
pub fn number(value: f64) -> String {
    let text = plain(value);
    if extreme(value) {
        return text.replace('-', "−");
    }
    let (sign, digits) = match text.strip_prefix('-') {
        Some(rest) => ("−", rest),
        None => ("", text.as_str()),
    };
    let (whole, fraction) = digits.split_once('.').unwrap_or((digits, ""));
    let mut out = String::from(sign);
    out.push_str(&group(whole));
    if !fraction.is_empty() {
        out.push('.');
        out.push_str(fraction);
    }
    out
}

/// The same number as Copy puts it on the clipboard: no grouping, an ASCII minus, and `e`
/// notation when it is extreme.
pub fn plain(value: f64) -> String {
    if extreme(value) {
        let text = format!("{value:.4e}");
        let (mantissa, exponent) = text.split_once('e').unwrap_or((&text, "0"));
        let mantissa = mantissa.trim_end_matches('0').trim_end_matches('.');
        return format!("{mantissa}e{exponent}");
    }
    let places = if value.abs() >= 1_000.0 { 2 } else { 4 };
    let text = format!("{value:.places$}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" {
        "0".to_owned()
    } else {
        text.to_owned()
    }
}

/// `8.7 × 10¹`: scientific notation with a real exponent.
pub fn scientific(value: f64) -> String {
    const DIGITS: [char; 10] = ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'];
    if value == 0.0 {
        return "0".to_owned();
    }
    let mut exponent = value.abs().log10().floor() as i32;
    let mut mantissa = value / 10f64.powi(exponent);
    // 9.99996 shows as 10 at four decimals: one more power of ten.
    if (mantissa.abs() * 1e4).round() >= 1e5 {
        exponent += 1;
        mantissa /= 10.0;
    }
    let mut power: String = exponent
        .unsigned_abs()
        .to_string()
        .chars()
        .map(|d| DIGITS[d as usize - '0' as usize])
        .collect();
    if exponent < 0 {
        power.insert(0, '⁻');
    }
    format!("{} × 10{power}", number(mantissa))
}

fn group(digits: &str) -> String {
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

const ONES: [&str; 20] = [
    "zero",
    "one",
    "two",
    "three",
    "four",
    "five",
    "six",
    "seven",
    "eight",
    "nine",
    "ten",
    "eleven",
    "twelve",
    "thirteen",
    "fourteen",
    "fifteen",
    "sixteen",
    "seventeen",
    "eighteen",
    "nineteen",
];
const TENS: [&str; 10] = [
    "", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety",
];

/// `Eighty-seven`: a whole number below a trillion in words, or `None`.
pub fn words(value: f64) -> Option<String> {
    if value.fract() != 0.0 || value.abs() >= 1e12 {
        return None;
    }
    let n = value.abs() as u64;
    let mut text = if n == 0 { "zero".to_owned() } else { spell(n) };
    if value < 0.0 {
        text.insert_str(0, "minus ");
    }
    let mut chars = text.chars();
    chars
        .next()
        .map(|first| first.to_uppercase().chain(chars).collect())
}

fn spell(n: u64) -> String {
    const SCALES: [(u64, &str); 3] = [
        (1_000_000_000, "billion"),
        (1_000_000, "million"),
        (1_000, "thousand"),
    ];
    for (size, name) in SCALES {
        if n >= size {
            let rest = n % size;
            let head = format!("{} {name}", spell(n / size));
            return if rest == 0 {
                head
            } else {
                format!("{head} {}", spell(rest))
            };
        }
    }
    match n {
        0..=19 => ONES[n as usize].to_owned(),
        20..=99 if n.is_multiple_of(10) => TENS[(n / 10) as usize].to_owned(),
        20..=99 => format!("{}-{}", TENS[(n / 10) as usize], ONES[(n % 10) as usize]),
        _ if n.is_multiple_of(100) => format!("{} hundred", ONES[(n / 100) as usize]),
        _ => format!("{} hundred {}", ONES[(n / 100) as usize], spell(n % 100)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers() {
        assert_eq!(number(1234567.0), "1,234,567");
        assert_eq!(number(3.106_855_96), "3.1069");
        assert_eq!(number(-9.0), "−9");
        assert_eq!(plain(-9.5), "-9.5");
        assert_eq!(number(5468.066), "5,468.07");
        assert_eq!(scientific(87.0), "8.7 × 10¹");
        assert_eq!(scientific(99_999.9), "1 × 10⁵");
        assert_eq!(number(-2.5e20), "−2.5e20");
        assert_eq!(number(1.0 / 300_000.0), "3.3333e−6");
        assert_eq!(plain(2.5e20), "2.5e20");
    }

    #[test]
    fn in_words() {
        assert_eq!(words(87.0).as_deref(), Some("Eighty-seven"));
        assert_eq!(words(1024.0).as_deref(), Some("One thousand twenty-four"));
        assert_eq!(words(2.5), None);
    }
}
