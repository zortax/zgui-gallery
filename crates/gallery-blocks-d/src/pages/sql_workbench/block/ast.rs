//! What the parser understands: one statement, and the error it reports when it cannot.

use std::ops::Range;

/// A name as written, folded to lower case unless it was quoted, and where it was written.
#[derive(Clone, PartialEq, Debug)]
pub struct Name {
    pub text: String,
    pub at: Range<usize>,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Item {
    /// `*`
    Star,
    /// A column, perhaps renamed.
    Column(Name, Option<String>),
    /// `count(*)`, perhaps renamed.
    Count(Range<usize>, Option<String>),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Op {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    Like,
    ILike,
    IsNull,
    IsNotNull,
}

impl Op {
    pub fn sql(self) -> &'static str {
        match self {
            Self::Eq => "=",
            Self::Ne => "<>",
            Self::Lt => "<",
            Self::Le => "<=",
            Self::Gt => ">",
            Self::Ge => ">=",
            Self::Like => "~~",
            Self::ILike => "~~*",
            Self::IsNull => "IS NULL",
            Self::IsNotNull => "IS NOT NULL",
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub enum Literal {
    Number(f64),
    Text(String),
    Bool(bool),
    /// Nothing to compare with: `IS NULL`, or a bare boolean column.
    None,
}

/// `column op value`. A bare boolean column is `column = true`, `NOT column` is `= false`.
#[derive(Clone, PartialEq, Debug)]
pub struct Cond {
    pub column: Name,
    pub op: Op,
    pub value: Literal,
    /// Where the literal was written, for a type error.
    pub value_at: Range<usize>,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Order {
    pub key: Name,
    pub desc: bool,
}

/// `SELECT … FROM table [WHERE …] [GROUP BY …] [ORDER BY …] [LIMIT n]`.
#[derive(Clone, PartialEq, Debug)]
pub struct Select {
    pub items: Vec<Item>,
    pub schema: Option<Name>,
    pub table: Name,
    pub filter: Vec<Cond>,
    pub group: Vec<Name>,
    pub order: Vec<Order>,
    pub limit: Option<usize>,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Statement {
    Select(Select),
    /// `EXPLAIN` in front of a select.
    Explain(Select),
    /// A statement the sandbox answers from a table of its own (`SELECT version()`, `SHOW …`).
    Canned(&'static str),
    /// A statement that writes, which a read-only transaction refuses.
    Write(String),
    /// `BEGIN`, `COMMIT`, `ROLLBACK`.
    Transaction(String),
}

/// An error as Postgres reports it: a message, perhaps a hint, and where in the statement.
#[derive(Clone, PartialEq, Debug)]
pub struct SqlError {
    pub message: String,
    pub hint: Option<String>,
    /// Bytes of the statement.
    pub at: Range<usize>,
}

impl SqlError {
    pub fn new(message: impl Into<String>, at: Range<usize>) -> Self {
        Self {
            message: message.into(),
            hint: None,
            at,
        }
    }

    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }
}
