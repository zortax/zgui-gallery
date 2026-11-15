//! What a cell holds once its formula has been worked out.

/// Why a formula has no value.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Error {
    /// A reference to a cell that is not on the sheet, or to a sheet that does not exist.
    Ref,
    /// A cell that depends on itself, through however many others.
    Cycle,
    Div0,
    /// Text where a number was needed.
    Value,
    /// A function this sheet does not know.
    Name,
    /// A formula that does not read.
    Parse,
}

impl Error {
    /// What the cell shows.
    pub fn code(self) -> &'static str {
        match self {
            Error::Ref | Error::Cycle => "#REF!",
            Error::Div0 => "#DIV/0!",
            Error::Value => "#VALUE!",
            Error::Name => "#NAME?",
            Error::Parse => "#ERROR!",
        }
    }

    pub fn from_code(code: &str) -> Self {
        match code {
            "#DIV/0!" => Error::Div0,
            "#VALUE!" => Error::Value,
            "#NAME?" => Error::Name,
            "#ERROR!" => Error::Parse,
            _ => Error::Ref,
        }
    }

    /// What the status bar says about it.
    pub fn explain(self) -> &'static str {
        match self {
            Error::Ref => "Refers to a cell or sheet that does not exist",
            Error::Cycle => "Circular reference: the formula depends on its own result",
            Error::Div0 => "Division by zero",
            Error::Value => "Text was used where a number is needed",
            Error::Name => "Unknown function name",
            Error::Parse => "The formula could not be read",
        }
    }
}

/// A cell's value.
#[derive(Clone, PartialEq, Debug, Default)]
pub enum Value {
    #[default]
    Empty,
    Number(f64),
    Text(String),
    Error(Error),
}

impl Value {
    /// What a typed entry means when it is not a formula: `1,250`, `-3.5` and `6.5%` are
    /// numbers, anything else is text.
    pub fn literal(input: &str) -> Self {
        let trimmed = input.trim();
        if trimmed.is_empty() {
            return Value::Empty;
        }
        let (body, scale) = trimmed
            .strip_suffix('%')
            .map_or((trimmed, 1.0), |body| (body, 100.0));
        let body = body.strip_prefix('$').unwrap_or(body).replace(',', "");
        match body.parse::<f64>() {
            Ok(n) if n.is_finite() => Value::Number(n / scale),
            _ => Value::Text(input.to_owned()),
        }
    }

    pub fn number(&self) -> Option<f64> {
        match self {
            Value::Number(n) => Some(*n),
            _ => None,
        }
    }
}
