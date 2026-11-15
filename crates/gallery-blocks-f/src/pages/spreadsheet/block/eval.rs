//! Works out every cell of the workbook.
//!
//! The whole workbook is evaluated after every edit. Each cell is computed once, on first need,
//! and remembered, so a cell that many others depend on costs one evaluation; a cell found again
//! while it is still being computed is a circular reference. A budget of a few hundred cells
//! takes well under a millisecond, which is less than tracking dependencies would cost to keep.

use std::collections::{HashMap, HashSet};

use super::addr::{Addr, Area};
use super::formula::{CellRef, Expr, parse};
use super::model::SheetData;
use super::value::{Error, Value};

/// Every cell's value, by sheet index and address. Empty cells are absent.
pub type Values = HashMap<(usize, Addr), Value>;

pub fn evaluate(sheets: &[SheetData]) -> Values {
    let mut run = Evaluator {
        sheets,
        done: HashMap::new(),
        busy: HashSet::new(),
    };
    for (index, sheet) in sheets.iter().enumerate() {
        for at in sheet.cells.keys() {
            run.cell(index, *at);
        }
    }
    run.done
}

struct Evaluator<'a> {
    sheets: &'a [SheetData],
    done: Values,
    /// The cells being computed right now, for finding cycles.
    busy: HashSet<(usize, Addr)>,
}

impl Evaluator<'_> {
    fn cell(&mut self, sheet: usize, at: Addr) -> Value {
        if let Some(value) = self.done.get(&(sheet, at)) {
            return value.clone();
        }
        let input = self.sheets[sheet].input(at);
        let value = match input.strip_prefix('=') {
            None => Value::literal(input),
            Some(body) => {
                if !self.busy.insert((sheet, at)) {
                    return Value::Error(Error::Cycle);
                }
                let value = match parse(body) {
                    Ok(expr) => self.eval(sheet, &expr),
                    Err(error) => Value::Error(error),
                };
                self.busy.remove(&(sheet, at));
                value
            }
        };
        if value != Value::Empty {
            self.done.insert((sheet, at), value.clone());
        }
        value
    }

    /// Which sheet a reference points into: its own, or the one it names.
    fn sheet_of(&self, here: usize, cell: &CellRef) -> Option<usize> {
        match &cell.sheet {
            None => Some(here),
            Some(name) => self
                .sheets
                .iter()
                .position(|s| s.name.eq_ignore_ascii_case(name)),
        }
    }

    fn referenced(&mut self, here: usize, cell: &CellRef) -> Value {
        match (self.sheet_of(here, cell), cell.addr()) {
            (Some(sheet), Some(at)) => self.cell(sheet, at),
            _ => Value::Error(Error::Ref),
        }
    }

    fn eval(&mut self, here: usize, expr: &Expr) -> Value {
        match expr {
            Expr::Number(n) => Value::Number(*n),
            Expr::Text(t) => Value::Text(t.clone()),
            Expr::Error(e) => Value::Error(*e),
            // A formula that is only a reference to an empty cell shows 0, as in every
            // spreadsheet.
            Expr::Cell(cell) => match self.referenced(here, cell) {
                Value::Empty => Value::Number(0.0),
                value => value,
            },
            Expr::Range(..) => Value::Error(Error::Value),
            Expr::Negate(inner) => match self.number(here, inner) {
                Ok(n) => Value::Number(-n),
                Err(e) => Value::Error(e),
            },
            Expr::Binary(op, left, right) => {
                let (a, b) = match (self.number(here, left), self.number(here, right)) {
                    (Ok(a), Ok(b)) => (a, b),
                    (Err(e), _) | (_, Err(e)) => return Value::Error(e),
                };
                match op {
                    '+' => Value::Number(a + b),
                    '-' => Value::Number(a - b),
                    '*' => Value::Number(a * b),
                    '/' if b == 0.0 => Value::Error(Error::Div0),
                    '/' => Value::Number(a / b),
                    _ => Value::Number(a.powf(b)),
                }
            }
            Expr::Call(name, args) => self.call(here, name, args),
        }
    }

    /// An operand of arithmetic: empty is 0, text is an error.
    fn number(&mut self, here: usize, expr: &Expr) -> Result<f64, Error> {
        match self.eval(here, expr) {
            Value::Number(n) => Ok(n),
            Value::Empty => Ok(0.0),
            Value::Text(_) => Err(Error::Value),
            Value::Error(e) => Err(e),
        }
    }

    /// The values a function was given, with ranges spread out. Text and empty cells inside a
    /// range are kept, so that each function can decide to skip them.
    fn arguments(&mut self, here: usize, args: &[Expr]) -> Vec<Value> {
        let mut out = Vec::new();
        for arg in args {
            match arg {
                Expr::Range(from, to) => {
                    match (self.sheet_of(here, from), from.addr(), to.addr()) {
                        (Some(sheet), Some(a), Some(b)) => {
                            for at in Area::spanning(a, b).cells() {
                                out.push(self.cell(sheet, at));
                            }
                        }
                        _ => out.push(Value::Error(Error::Ref)),
                    }
                }
                Expr::Cell(cell) => out.push(self.referenced(here, cell)),
                other => out.push(self.eval(here, other)),
            }
        }
        out
    }

    fn call(&mut self, here: usize, name: &str, args: &[Expr]) -> Value {
        let values = self.arguments(here, args);
        if let Some(error) = values.iter().find_map(|v| match v {
            Value::Error(e) => Some(*e),
            _ => None,
        }) {
            return Value::Error(error);
        }
        let numbers: Vec<f64> = values.iter().filter_map(Value::number).collect();
        let result = match name {
            "SUM" => Some(numbers.iter().sum()),
            "AVG" | "AVERAGE" if numbers.is_empty() => return Value::Error(Error::Div0),
            "AVG" | "AVERAGE" => Some(numbers.iter().sum::<f64>() / numbers.len() as f64),
            "MIN" => Some(numbers.iter().copied().reduce(f64::min).unwrap_or(0.0)),
            "MAX" => Some(numbers.iter().copied().reduce(f64::max).unwrap_or(0.0)),
            "COUNT" => Some(numbers.len() as f64),
            "ABS" => numbers.first().map(|n| n.abs()),
            "ROUND" => numbers.first().map(|n| {
                let scale = 10f64.powi(numbers.get(1).copied().unwrap_or(0.0) as i32);
                (n * scale).round() / scale
            }),
            _ => return Value::Error(Error::Name),
        };
        result.map_or(Value::Error(Error::Value), Value::Number)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pages::spreadsheet::block::model::Cell;

    fn sheet(name: &str, cells: &[(&str, &str)]) -> SheetData {
        SheetData {
            name: name.to_owned(),
            cells: cells
                .iter()
                .map(|(at, input)| {
                    let cell = Cell {
                        input: (*input).to_owned(),
                        ..Cell::default()
                    };
                    (Addr::parse(at).unwrap(), cell)
                })
                .collect(),
        }
    }

    fn at(values: &Values, sheet: usize, cell: &str) -> Value {
        values
            .get(&(sheet, Addr::parse(cell).unwrap()))
            .cloned()
            .unwrap_or_default()
    }

    #[test]
    fn arithmetic_ranges_and_functions() {
        let book = [sheet(
            "Budget",
            &[
                ("A1", "10"),
                ("A2", "20"),
                ("A3", "label"),
                ("B1", "=SUM(A1:A3)*(1+50%)"),
                ("B2", "=AVG(A1:A2) − 5 × 2"),
                ("B3", "=MAX(A1:A2)/MIN(A1,A2)^2"),
                ("B4", "=COUNT(A1:A3)"),
            ],
        )];
        let values = evaluate(&book);
        assert_eq!(at(&values, 0, "B1"), Value::Number(45.0));
        assert_eq!(at(&values, 0, "B2"), Value::Number(5.0));
        assert_eq!(at(&values, 0, "B3"), Value::Number(0.2));
        assert_eq!(at(&values, 0, "B4"), Value::Number(2.0));
    }

    #[test]
    fn errors_and_other_sheets() {
        let book = [
            sheet(
                "Budget",
                &[
                    ("A1", "=1/0"),
                    ("A2", "=A3"),
                    ("A3", "=A2+1"),
                    ("A4", "=AA1"),
                    ("A5", "=Rates!B2*2"),
                    ("A6", "=Nowhere!B2"),
                    ("A7", "=FOO(1)"),
                    ("A8", "=(1+"),
                    ("A9", "=A10&"),
                ],
            ),
            sheet("Rates", &[("B2", "6.5%")]),
        ];
        let values = evaluate(&book);
        assert_eq!(at(&values, 0, "A1"), Value::Error(Error::Div0));
        assert_eq!(at(&values, 0, "A2"), Value::Error(Error::Cycle));
        assert_eq!(at(&values, 0, "A4"), Value::Error(Error::Ref));
        assert_eq!(at(&values, 0, "A5"), Value::Number(0.13));
        assert_eq!(at(&values, 0, "A6"), Value::Error(Error::Ref));
        assert_eq!(at(&values, 0, "A7"), Value::Error(Error::Name));
        assert_eq!(at(&values, 0, "A8"), Value::Error(Error::Parse));
    }

    #[test]
    fn shifting_keeps_pinned_references() {
        use crate::pages::spreadsheet::block::formula::shift;
        assert_eq!(shift("=SUM(B6:B8)", 1, 0), "=SUM(C6:C8)");
        assert_eq!(shift("=B6*(1+Rates!$B$4)", 0, 2), "=B8*(1+Rates!$B$4)");
        assert_eq!(shift("=F6/$F9 + F$9", 0, 1), "=F7/$F10 + F$9");
        assert_eq!(shift("=A1", 0, -1), "=#REF!");
    }
}
