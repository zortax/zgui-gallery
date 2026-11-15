//! What the fill handle writes: the selection's pattern carried on into the cells it is dragged
//! over.
//!
//! Formulas move their relative references along; numbers continue their step (`10, 20` gives
//! `30, 40`); text ending in a number counts on (`Week 1` gives `Week 2`), quarters and months go
//! round; anything else is copied.

use super::addr::{Addr, Area};
use super::format;
use super::formula::shift;
use super::model::{Cell, NumberKind, SheetData};
use super::value::Value;

const MONTHS: [&str; 12] = [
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
const DAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];

/// The cells of `target` outside `source`, filled from it. `target` contains `source` and
/// extends it on one side.
pub fn fill(sheet: &SheetData, source: Area, target: Area) -> Vec<(Addr, Cell)> {
    let down = target.height() > source.height();
    let mut out = Vec::new();
    // Each line of the fill (a column when filling down, a row when filling across) continues
    // its own sequence.
    let lines: Vec<u32> = if down {
        (u32::from(source.from.col)..=u32::from(source.to.col)).collect()
    } else {
        (source.from.row..=source.to.row).collect()
    };
    for line in lines {
        let place = |i: i64| {
            if down {
                Addr::new(line as u16, (i64::from(source.from.row) + i) as u32)
            } else {
                Addr::new((i64::from(source.from.col) + i) as u16, line)
            }
        };
        let len = if down {
            i64::from(source.height())
        } else {
            i64::from(source.width())
        };
        let seq: Vec<Cell> = (0..len)
            .map(|i| sheet.cells.get(&place(i)).cloned().unwrap_or_default())
            .collect();
        let inputs: Vec<&str> = seq.iter().map(|c| c.input.as_str()).collect();
        let (first, last) = if down {
            (
                i64::from(target.from.row) - i64::from(source.from.row),
                i64::from(target.to.row) - i64::from(source.from.row),
            )
        } else {
            (
                i64::from(target.from.col) - i64::from(source.from.col),
                i64::from(target.to.col) - i64::from(source.from.col),
            )
        };
        for k in (first..=last).filter(|k| !(0..len).contains(k)) {
            let from = k.rem_euclid(len);
            let source_cell = &seq[from as usize];
            let moved = (k - from) as i32;
            let input = if source_cell.input.starts_with('=') {
                let (dc, dr) = if down { (0, moved) } else { (moved, 0) };
                shift(&source_cell.input, dc, dr)
            } else {
                series(&inputs, k).unwrap_or_else(|| source_cell.input.clone())
            };
            out.push((
                place(k),
                Cell {
                    input,
                    style: source_cell.style,
                },
            ));
        }
    }
    out
}

/// The `k`th entry of the sequence `inputs` starts, counting the first as 0, when it is one.
fn series(inputs: &[&str], k: i64) -> Option<String> {
    if inputs.iter().any(|i| i.starts_with('=')) {
        return None;
    }
    let numbers: Option<Vec<f64>> = inputs.iter().map(|i| Value::literal(i).number()).collect();
    if let Some(numbers) = numbers {
        // One number is copied, as in every spreadsheet; two or more set the step.
        let [first, .., last] = numbers[..] else {
            return None;
        };
        let step = (last - first) / (numbers.len() - 1) as f64;
        return Some(format::number(
            first + step * k as f64,
            NumberKind::General,
            0,
        ));
    }
    named(inputs, k, &MONTHS)
        .or_else(|| named(inputs, k, &DAYS))
        .or_else(|| counted(inputs, k))
}

/// Months or days, written in full or as three letters, going round.
fn named(inputs: &[&str], k: i64, names: &[&str]) -> Option<String> {
    let find = |text: &str| {
        names.iter().position(|name| {
            name.eq_ignore_ascii_case(text)
                || (text.len() == 3 && name[..3].eq_ignore_ascii_case(text))
        })
    };
    let index = find(inputs[0])? as i64;
    let step = match inputs.get(1) {
        Some(next) => find(next)? as i64 - index,
        None => 1,
    };
    let name = names[(index + step * k).rem_euclid(names.len() as i64) as usize];
    Some(if inputs[0].len() == 3 {
        name[..3].to_owned()
    } else {
        name.to_owned()
    })
}

/// Text ending in a number counts on: `Week 3`, `Week 4`. `Q1`…`Q4` goes round.
fn counted(inputs: &[&str], k: i64) -> Option<String> {
    let split = |text: &str| {
        let digits = text.bytes().rev().take_while(u8::is_ascii_digit).count();
        let (stem, number) = text.split_at(text.len() - digits);
        Some((stem.to_owned(), number.parse::<i64>().ok()?))
    };
    let parts: Vec<(String, i64)> = inputs.iter().map(|i| split(i)).collect::<Option<_>>()?;
    let stem = &parts[0].0;
    if stem.is_empty() || parts.iter().any(|(s, _)| s != stem) {
        return None;
    }
    let first = parts[0].1;
    let step = match parts.len() {
        1 => 1,
        n => (parts[n - 1].1 - first) / (n as i64 - 1),
    };
    let next = first + step * k;
    let quarters = stem.ends_with('Q') && parts.iter().all(|(_, n)| (1..=4).contains(n));
    let next = if quarters {
        (next - 1).rem_euclid(4) + 1
    } else {
        next
    };
    Some(format!("{stem}{next}"))
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    fn inputs(sheet: &[(&str, &str)], source: &str, target: &str) -> Vec<(String, String)> {
        let sheet = SheetData {
            name: "Sheet1".to_owned(),
            cells: sheet
                .iter()
                .map(|(at, input)| {
                    let cell = Cell {
                        input: (*input).to_owned(),
                        ..Cell::default()
                    };
                    (Addr::parse(at).unwrap(), cell)
                })
                .collect::<HashMap<_, _>>(),
        };
        let area = |text: &str| {
            let (a, b) = text.split_once(':').unwrap();
            Area::spanning(Addr::parse(a).unwrap(), Addr::parse(b).unwrap())
        };
        let mut out: Vec<(String, String)> = fill(&sheet, area(source), area(target))
            .into_iter()
            .map(|(at, cell)| (at.name(), cell.input))
            .collect();
        out.sort();
        out
    }

    fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
        list.iter()
            .map(|(a, b)| ((*a).to_owned(), (*b).to_owned()))
            .collect()
    }

    #[test]
    fn series_continue_and_formulas_move() {
        assert_eq!(
            inputs(&[("A1", "10"), ("A2", "20")], "A1:A2", "A1:A4"),
            pairs(&[("A3", "30"), ("A4", "40")])
        );
        assert_eq!(
            inputs(&[("B1", "Q3"), ("C1", "Q4")], "B1:C1", "B1:E1"),
            pairs(&[("D1", "Q1"), ("E1", "Q2")])
        );
        assert_eq!(
            inputs(&[("A1", "Mar")], "A1:A1", "A1:A2"),
            pairs(&[("A2", "Apr")])
        );
        assert_eq!(
            inputs(&[("C2", "=SUM(A2:B2)*$D$1")], "C2:C2", "C2:C3"),
            pairs(&[("C3", "=SUM(A3:B3)*$D$1")])
        );
        assert_eq!(
            inputs(&[("A1", "Week 7")], "A1:A1", "A1:A2"),
            pairs(&[("A2", "Week 8")])
        );
    }
}
