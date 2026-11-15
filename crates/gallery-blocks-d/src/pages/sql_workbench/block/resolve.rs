//! Names checked against the catalog, and conditions turned into tests on rows.

use std::cmp::Ordering;

use super::ast::{Cond, Literal, Name, Op, SqlError};
use super::catalog::{RelationDef, elsewhere, relation};
use super::clock::days_from_civil;
use super::value::{Type, Value};

/// The relation a query reads, or the error Postgres gives for it.
pub fn table(
    schema: Option<&Name>,
    table: &Name,
) -> Result<(usize, &'static RelationDef), SqlError> {
    if let Some(found) = relation(schema.map(|s| s.text.as_str()), &table.text) {
        return Ok(found);
    }
    let written = match schema {
        Some(s) => format!("{}.{}", s.text, table.text),
        None => table.text.clone(),
    };
    let at = schema.map_or(table.at.start, |s| s.at.start)..table.at.end;
    let error = SqlError::new(format!("relation \"{written}\" does not exist"), at);
    Err(match elsewhere(&table.text) {
        Some(rel) if schema.is_none() => error.hint(format!(
            "There is a relation \"{}.{}\", but schema \"{}\" is not on the search_path.",
            rel.schema, rel.name, rel.schema
        )),
        _ => error,
    })
}

/// The index of a column, or `column "…" does not exist` with the nearest real name as a hint.
pub fn column(rel: &RelationDef, name: &Name) -> Result<usize, SqlError> {
    rel.column(&name.text).ok_or_else(|| {
        let error = SqlError::new(
            format!("column \"{}\" does not exist", name.text),
            name.at.clone(),
        );
        let nearest = rel
            .columns
            .iter()
            .map(|c| (distance(c.name, &name.text), c.name))
            .min()
            .filter(|(d, _)| *d <= 2);
        match nearest {
            Some((_, near)) => error.hint(format!(
                "Perhaps you meant to reference the column \"{}.{near}\".",
                rel.name
            )),
            None => error,
        }
    })
}

/// Levenshtein distance, for "Perhaps you meant".
fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut last = row[0];
        row[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let next = (last + usize::from(ca != *cb))
                .min(row[j] + 1)
                .min(row[j + 1] + 1);
            last = row[j + 1];
            row[j + 1] = next;
        }
    }
    row[b.len()]
}

/// A condition compiled against its column: which column, and the test on its value.
pub struct Test {
    pub column: usize,
    op: Op,
    value: Value,
    pattern: Option<(String, bool)>,
}

impl Test {
    pub fn new(rel: &RelationDef, cond: &Cond) -> Result<Self, SqlError> {
        let column = column(rel, &cond.column)?;
        let ty = rel.columns[column].ty;
        let mismatch = |right: &str| {
            SqlError::new(format!("operator does not exist: {} {} {right}", ty.name(), cond.op.sql()), cond.value_at.clone())
                .hint("No operator matches the given name and argument types. You might need to add explicit type casts.")
        };
        let invalid = |text: &str| {
            SqlError::new(
                format!("invalid input syntax for type {}: \"{text}\"", ty.name()),
                cond.value_at.clone(),
            )
        };
        let value = match (&cond.value, ty) {
            (Literal::None, _) => Value::Null,
            (Literal::Bool(b), Type::Bool) => Value::Bool(*b),
            (Literal::Bool(_), _) => return Err(mismatch("boolean")),
            (Literal::Number(n), Type::BigInt | Type::Integer) => Value::Int(*n as i64),
            (Literal::Number(n), Type::Numeric) => Value::Money((n * 100.0).round() as i64),
            (Literal::Number(_), _) => return Err(mismatch("integer")),
            (Literal::Text(t), Type::BigInt | Type::Integer) => {
                Value::Int(t.trim().parse().map_err(|_| invalid(t))?)
            }
            (Literal::Text(t), Type::Numeric) => Value::Money(
                (t.trim().parse::<f64>().map_err(|_| invalid(t))? * 100.0).round() as i64,
            ),
            (Literal::Text(t), Type::Bool) => match t.to_lowercase().as_str() {
                "t" | "true" | "yes" | "on" | "1" => Value::Bool(true),
                "f" | "false" | "no" | "off" | "0" => Value::Bool(false),
                _ => return Err(invalid(t)),
            },
            (Literal::Text(t), Type::Timestamptz) => {
                Value::Time(moment(t).ok_or_else(|| invalid(t))?)
            }
            (Literal::Text(t), Type::Date) => {
                Value::Date(moment(t).ok_or_else(|| invalid(t))? / 86_400)
            }
            (Literal::Text(t), _) => Value::text(t),
        };
        let pattern = match (cond.op, &value) {
            (Op::Like | Op::ILike, Value::Text(t)) => Some((t.to_string(), cond.op == Op::ILike)),
            (Op::Like | Op::ILike, _) => return Err(mismatch("unknown")),
            _ => None,
        };
        Ok(Self {
            column,
            op: cond.op,
            value,
            pattern,
        })
    }

    pub fn passes(&self, row: &[Value]) -> bool {
        let v = &row[self.column];
        match self.op {
            Op::IsNull => return v.is_null(),
            Op::IsNotNull => return !v.is_null(),
            _ if v.is_null() => return false,
            _ => {}
        }
        if let Some((pattern, fold)) = &self.pattern {
            let text = v.display();
            return if *fold {
                like(&text.to_lowercase(), &pattern.to_lowercase())
            } else {
                like(&text, pattern)
            };
        }
        let order = v.compare(&self.value);
        match self.op {
            Op::Eq => order == Ordering::Equal,
            Op::Ne => order != Ordering::Equal,
            Op::Lt => order == Ordering::Less,
            Op::Le => order != Ordering::Greater,
            Op::Gt => order == Ordering::Greater,
            Op::Ge => order != Ordering::Less,
            _ => false,
        }
    }
}

/// `LIKE` with `%` and `_`, matched greedily: after a mismatch, the last `%` takes one more
/// character, so a pattern of many `%` stays linear in the text.
fn like(text: &str, pattern: &str) -> bool {
    let (t, p): (Vec<char>, Vec<char>) = (text.chars().collect(), pattern.chars().collect());
    let (mut ti, mut pi, mut star) = (0, 0, None);
    while ti < t.len() {
        match p.get(pi) {
            Some('%') => {
                star = Some((pi, ti));
                pi += 1;
            }
            Some(&c) if c == '_' || c == t[ti] => (ti, pi) = (ti + 1, pi + 1),
            _ => match star {
                Some((sp, st)) => {
                    star = Some((sp, st + 1));
                    (ti, pi) = (st + 1, sp + 1);
                }
                None => return false,
            },
        }
    }
    p[pi..].iter().all(|&c| c == '%')
}

/// `2026-10-01` or `2026-10-01 08:30[:00]` as seconds since the epoch.
fn moment(text: &str) -> Option<i64> {
    let text = text.trim();
    let (date, time) = text.split_once([' ', 'T']).unwrap_or((text, "00:00:00"));
    let mut d = date.split('-').map(|p| p.parse::<i64>().ok());
    let (y, m, day) = (d.next()??, d.next()??, d.next()??);
    if !(1..=12).contains(&m) || !(1..=31).contains(&day) {
        return None;
    }
    let mut t = time
        .trim_end_matches("+00")
        .split(':')
        .map(|p| p.parse::<i64>().ok());
    let (h, min, s) = (
        t.next()??,
        t.next().flatten().unwrap_or(0),
        t.next().flatten().unwrap_or(0),
    );
    Some(days_from_civil(y, m, day) * 86_400 + h * 3600 + min * 60 + s)
}
