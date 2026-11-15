use super::calc::{Answer, Worked};
use super::format::{number, plain};

/// One unit: the words it is typed as, its symbol and name, what it measures, and how many of
/// the measure's base unit it is.
struct Unit {
    words: &'static [&'static str],
    symbol: &'static str,
    name: &'static str,
    measure: Measure,
    factor: f64,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Measure {
    Length,
    Mass,
    Data,
    Time,
    Temperature,
}

const fn unit(
    words: &'static [&'static str],
    symbol: &'static str,
    name: &'static str,
    measure: Measure,
    factor: f64,
) -> Unit {
    Unit {
        words,
        symbol,
        name,
        measure,
        factor,
    }
}

#[rustfmt::skip]
const UNITS: &[Unit] = &[
    unit(&["km", "kilometre", "kilometres", "kilometer", "kilometers"], "km", "Kilometres", Measure::Length, 1000.0),
    unit(&["m", "metre", "metres", "meter", "meters"], "m", "Metres", Measure::Length, 1.0),
    unit(&["cm", "centimetre", "centimetres"], "cm", "Centimetres", Measure::Length, 0.01),
    unit(&["mm", "millimetre", "millimetres"], "mm", "Millimetres", Measure::Length, 0.001),
    unit(&["mi", "mile", "miles"], "mi", "Miles", Measure::Length, 1609.344),
    unit(&["yd", "yard", "yards"], "yd", "Yards", Measure::Length, 0.9144),
    unit(&["ft", "foot", "feet"], "ft", "Feet", Measure::Length, 0.3048),
    unit(&["in", "inch", "inches"], "in", "Inches", Measure::Length, 0.0254),
    unit(&["kg", "kilo", "kilos", "kilogram", "kilograms"], "kg", "Kilograms", Measure::Mass, 1.0),
    unit(&["g", "gram", "grams"], "g", "Grams", Measure::Mass, 0.001),
    unit(&["lb", "lbs", "pound", "pounds"], "lb", "Pounds", Measure::Mass, 0.453_592_37),
    unit(&["oz", "ounce", "ounces"], "oz", "Ounces", Measure::Mass, 0.028_349_523),
    unit(&["gb", "gigabyte", "gigabytes"], "GB", "Gigabytes", Measure::Data, 1e9),
    unit(&["mb", "megabyte", "megabytes"], "MB", "Megabytes", Measure::Data, 1e6),
    unit(&["kb", "kilobyte", "kilobytes"], "KB", "Kilobytes", Measure::Data, 1e3),
    unit(&["gib", "gibibyte", "gibibytes"], "GiB", "Gibibytes", Measure::Data, 1_073_741_824.0),
    unit(&["h", "hr", "hour", "hours"], "h", "Hours", Measure::Time, 3600.0),
    unit(&["min", "minute", "minutes"], "min", "Minutes", Measure::Time, 60.0),
    unit(&["s", "sec", "second", "seconds"], "s", "Seconds", Measure::Time, 1.0),
    unit(&["day", "days"], "d", "Days", Measure::Time, 86_400.0),
    unit(&["c", "°c", "celsius"], "°C", "Celsius", Measure::Temperature, 1.0),
    unit(&["f", "°f", "fahrenheit"], "°F", "Fahrenheit", Measure::Temperature, 1.0),
    unit(&["k", "kelvin"], "K", "Kelvin", Measure::Temperature, 1.0),
];

fn find_unit(word: &str) -> Option<&'static Unit> {
    let word = word.to_lowercase();
    UNITS.iter().find(|u| u.words.contains(&word.as_str()))
}

/// `5 km in miles`, `72 f to c`, `3.5 GB in MB`. A search of that shape whose units are
/// unknown, or measure different things, says so.
pub fn convert(query: &str) -> Option<Worked> {
    let words: Vec<&str> = query.split_whitespace().collect();
    let (amount, from, to) = match words.as_slice() {
        [amount, from, "in" | "to" | "as" | "=", to] => (amount.parse::<f64>().ok()?, *from, *to),
        [amount_unit, "in" | "to" | "as" | "=", to] => {
            let split = amount_unit.find(|c: char| !(c.is_ascii_digit() || c == '.'))?;
            let (amount, from) = amount_unit.split_at(split);
            (amount.parse::<f64>().ok()?, from, *to)
        }
        _ => return None,
    };
    let (from, to) = match (find_unit(from), find_unit(to)) {
        (Some(from), Some(to)) => (from, to),
        (None, _) => return Some(Err(format!("Unknown unit “{from}”"))),
        (_, None) => return Some(Err(format!("Unknown unit “{to}”"))),
    };
    if from.measure != to.measure {
        let to = to.name.to_lowercase();
        return Some(Err(format!("{} don’t convert to {to}", from.name)));
    }
    Some(Ok(answer(amount, from, to)))
}

fn answer(amount: f64, from: &'static Unit, to: &'static Unit) -> Answer {
    let value = to_unit(from_unit(amount, from), to);
    let also = UNITS
        .iter()
        .filter(|u| u.measure == from.measure && !std::ptr::eq(*u, from) && !std::ptr::eq(*u, to))
        .take(4)
        .map(|u| {
            (
                u.name,
                format!(
                    "{} {}",
                    number(to_unit(from_unit(amount, from), u)),
                    u.symbol
                ),
            )
        })
        .collect();
    Answer {
        input: format!("{} {}", number(amount), from.symbol),
        input_caption: from.name.to_owned(),
        output: format!("{} {}", number(value), to.symbol),
        output_caption: to.name.to_owned(),
        value: plain(value),
        also,
    }
}

/// The amount in the measure's base unit (kelvin, for temperatures).
fn from_unit(amount: f64, unit: &Unit) -> f64 {
    match unit.symbol {
        "°C" => amount + 273.15,
        "°F" => (amount - 32.0) * 5.0 / 9.0 + 273.15,
        _ => amount * unit.factor,
    }
}

fn to_unit(base: f64, unit: &Unit) -> f64 {
    match unit.symbol {
        "°C" => base - 273.15,
        "°F" => (base - 273.15) * 9.0 / 5.0 + 32.0,
        _ => base / unit.factor,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conversions() {
        let output = |query| convert(query).unwrap().unwrap().output;
        assert_eq!(output("5 km in miles"), "3.1069 mi");
        assert_eq!(output("212 f to c"), "100 °C");
        assert_eq!(output("5km in m"), "5,000 m");
    }

    #[test]
    fn problems() {
        let problem = |query| convert(query).unwrap().unwrap_err();
        assert_eq!(problem("5 km in mils"), "Unknown unit “mils”");
        assert_eq!(
            problem("5 km in kg"),
            "Kilometres don’t convert to kilograms"
        );
        assert!(convert("5 km").is_none());
    }
}
