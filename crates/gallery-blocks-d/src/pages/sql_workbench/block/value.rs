use std::cmp::Ordering;
use std::fmt::Write;
use std::sync::Arc;

use super::clock::{date_string, timestamp_string};

/// A column's type, as the catalog declares it and the grid labels it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Type {
    BigInt,
    Integer,
    /// `numeric(10,2)`: money, held in hundredths.
    Numeric,
    Text,
    Char(u8),
    Bool,
    Timestamptz,
    Date,
    Uuid,
}

impl Type {
    /// The name Postgres prints for it.
    pub fn name(self) -> String {
        match self {
            Self::BigInt => "bigint".into(),
            Self::Integer => "integer".into(),
            Self::Numeric => "numeric(10,2)".into(),
            Self::Text => "text".into(),
            Self::Char(n) => format!("char({n})"),
            Self::Bool => "boolean".into(),
            Self::Timestamptz => "timestamptz".into(),
            Self::Date => "date".into(),
            Self::Uuid => "uuid".into(),
        }
    }

    /// Whether the grid right-aligns it.
    pub fn is_number(self) -> bool {
        matches!(self, Self::BigInt | Self::Integer | Self::Numeric)
    }

    /// How wide the grid opens the column, in CSS pixels.
    pub fn width(self) -> f32 {
        match self {
            Self::BigInt | Self::Integer => 88.0,
            Self::Numeric => 104.0,
            Self::Text => 168.0,
            Self::Char(_) | Self::Bool => 84.0,
            Self::Timestamptz => 188.0,
            Self::Date => 108.0,
            Self::Uuid => 292.0,
        }
    }
}

/// One value of one row. Text is shared, so a result set copies rows cheaply.
#[derive(Clone, PartialEq, Debug)]
pub enum Value {
    Null,
    Int(i64),
    /// Hundredths.
    Money(i64),
    Text(Arc<str>),
    Bool(bool),
    /// Seconds since the epoch, UTC.
    Time(i64),
    /// Days since the epoch.
    Date(i64),
    Uuid(u128),
}

impl Value {
    pub fn text(s: &str) -> Self {
        Self::Text(Arc::from(s))
    }

    pub fn is_null(&self) -> bool {
        matches!(self, Self::Null)
    }

    /// The value as `psql` prints it; NULL prints as nothing.
    pub fn display(&self) -> String {
        match self {
            Self::Null => String::new(),
            Self::Int(n) => n.to_string(),
            Self::Money(c) => money(*c),
            Self::Text(s) => s.to_string(),
            Self::Bool(b) => if *b { "true" } else { "false" }.into(),
            Self::Time(t) => timestamp_string(*t),
            Self::Date(d) => date_string(*d),
            Self::Uuid(u) => uuid(*u),
        }
    }

    /// The order `ORDER BY` puts two non-null values of one column in.
    pub fn compare(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Self::Int(a), Self::Int(b))
            | (Self::Money(a), Self::Money(b))
            | (Self::Time(a), Self::Time(b))
            | (Self::Date(a), Self::Date(b)) => a.cmp(b),
            (Self::Text(a), Self::Text(b)) => a.cmp(b),
            (Self::Bool(a), Self::Bool(b)) => a.cmp(b),
            (Self::Uuid(a), Self::Uuid(b)) => a.cmp(b),
            _ => Ordering::Equal,
        }
    }

    /// Writes the value as one CSV field.
    pub fn write_csv(&self, out: &mut String) {
        csv_field(out, &self.display());
    }

    /// Writes the value as a JSON value.
    pub fn write_json(&self, out: &mut String) {
        match self {
            Self::Null => out.push_str("null"),
            Self::Int(n) => {
                let _ = write!(out, "{n}");
            }
            Self::Money(c) => out.push_str(&money(*c)),
            Self::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            _ => json_string(out, &self.display()),
        }
    }
}

/// A CSV field, quoted when it holds a comma, a quote or a line break.
pub fn csv_field(out: &mut String, text: &str) {
    if text.contains([',', '"', '\n', '\r']) {
        out.push('"');
        out.push_str(&text.replace('"', "\"\""));
        out.push('"');
    } else {
        out.push_str(text);
    }
}

/// A JSON string, with its quotes, backslashes and control characters escaped.
pub fn json_string(out: &mut String, text: &str) {
    out.push('"');
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            c if c < ' ' => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

/// Hundredths as `1234.50`.
fn money(cents: i64) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    format!("{sign}{}.{:02}", cents.abs() / 100, cents.abs() % 100)
}

/// A UUID in its canonical form.
fn uuid(u: u128) -> String {
    let hex = format!("{u:032x}");
    format!(
        "{}-{}-{}-{}-{}",
        &hex[0..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..32]
    )
}

/// `1234567` as `1,234,567`.
pub fn grouped(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}
