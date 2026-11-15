//! What a statement sends back: rows, a plan, a command tag, notices, or an error.

use super::ast::SqlError;
use super::catalog::Key;
use super::plan::PlanNode;
use super::value::{Type, Value};

#[derive(Clone, PartialEq, Debug)]
pub struct OutColumn {
    pub name: String,
    pub ty: Type,
    pub key: Key,
}

impl OutColumn {
    pub fn new(name: &str, ty: Type) -> Self {
        Self {
            name: name.to_owned(),
            ty,
            key: Key::None,
        }
    }
}

/// The rows of a result, and the columns that describe them.
#[derive(Clone, PartialEq, Debug)]
pub struct ResultSet {
    pub columns: Vec<OutColumn>,
    pub rows: Vec<Vec<Value>>,
    /// The relation the rows came from, for export file names and messages.
    pub source: String,
}

/// A statement that ran.
#[derive(Clone, PartialEq, Debug)]
pub struct Answer {
    pub rows: Option<ResultSet>,
    pub plan: Option<PlanNode>,
    /// `SELECT 1204`, `BEGIN`.
    pub tag: String,
    pub notices: Vec<String>,
}

/// What the worker hands back: the answer or the error, and how long the server took.
#[derive(Clone, PartialEq, Debug)]
pub struct Executed {
    pub answer: Result<Answer, SqlError>,
    /// The server's own execution time.
    pub server_ms: u64,
    /// The whole round trip, execution and fetching, which the simulation waits for.
    pub latency_ms: u64,
}
