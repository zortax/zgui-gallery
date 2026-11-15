//! The server: runs one statement over the generated data. Plain, synchronous and `Send`, so it
//! runs on a worker thread.

use std::cmp::Ordering;
use std::collections::HashMap;

use super::answer::{Answer, Executed, OutColumn};
use super::ast::{SqlError, Statement};
use super::canned;
use super::database::database;
use super::parser::parse;
use super::query::{Selected, run_select};
use super::value::Value;

/// Runs `sql`; with `explain`, only plans it.
pub fn execute(sql: &str, explain: bool) -> Executed {
    let statement = match parse(sql) {
        Ok(statement) => statement,
        Err(error) => return failed(error, 2),
    };
    match statement {
        Statement::Canned(key) => {
            let mut answer = canned::answer(key);
            answer.plan = Some(canned::plan(key));
            if explain {
                answer.rows = None;
                answer.tag = "EXPLAIN".into();
            }
            let fetched = answer.rows.as_ref().map_or(0, |r| r.rows.len());
            done(answer, 3, fetched)
        }
        Statement::Write(verb) => failed(
            SqlError::new(
                format!("cannot execute {verb} in a read-only transaction"),
                0..verb.len(),
            )
            .hint(
                "The connection is read-only. Switch it to read-write in the connection settings.",
            ),
            1,
        ),
        Statement::Transaction(verb) => {
            let notices = if verb == "BEGIN" {
                Vec::new()
            } else {
                vec!["WARNING:  there is no transaction in progress".to_owned()]
            };
            done(
                Answer {
                    rows: None,
                    plan: None,
                    tag: verb,
                    notices,
                },
                1,
                0,
            )
        }
        Statement::Select(select) | Statement::Explain(select) => {
            let only_plan = explain
                || matches!(sql.trim_start().get(..7), Some(s) if s.eq_ignore_ascii_case("explain"));
            match run_select(database(), &select) {
                Err(error) => failed(error, 3),
                Ok(Selected {
                    rows,
                    plan,
                    scanned,
                }) => {
                    let fetched = if only_plan { 0 } else { rows.rows.len() };
                    let tag = if only_plan {
                        "EXPLAIN".into()
                    } else {
                        format!("SELECT {}", rows.rows.len())
                    };
                    let server = 2 + scanned as u64 / 400 + fetched as u64 / 300;
                    let answer = Answer {
                        rows: (!only_plan).then_some(rows),
                        plan: Some(plan),
                        tag,
                        notices: Vec::new(),
                    };
                    let mut executed = done(answer, server, fetched);
                    // A scan of a whole large table takes its time; a planned-only statement does not.
                    if !only_plan {
                        executed.latency_ms =
                            (executed.latency_ms + scanned as u64 / 14).min(1_500);
                    }
                    executed
                }
            }
        }
    }
}

fn failed(error: SqlError, server_ms: u64) -> Executed {
    Executed {
        answer: Err(error),
        server_ms,
        latency_ms: 200 + server_ms * 7,
    }
}

/// The round trip: at least 200 ms of network, then the rows' transfer, at most 1.5 s.
fn done(answer: Answer, server_ms: u64, fetched: usize) -> Executed {
    let latency_ms = (200 + server_ms + fetched as u64 / 9).min(1_500);
    Executed {
        answer: Ok(answer),
        server_ms,
        latency_ms,
    }
}

/// Rows grouped by the values of `keys`, with how many fell into each group, in first-seen order.
pub fn group_counts(rows: &[&Vec<Value>], keys: &[usize]) -> Vec<(Vec<Value>, i64)> {
    let mut index: HashMap<Vec<String>, usize> = HashMap::new();
    let mut out: Vec<(Vec<Value>, i64)> = Vec::new();
    for row in rows {
        let key: Vec<String> = keys
            .iter()
            .map(|&k| row[k].display() + if row[k].is_null() { "\0" } else { "" })
            .collect();
        let slot = *index.entry(key).or_insert_with(|| {
            out.push((keys.iter().map(|&k| row[k].clone()).collect(), 0));
            out.len() - 1
        });
        out[slot].1 += 1;
    }
    out
}

/// The order of two values under `ORDER BY`: NULLs last ascending and first descending.
pub fn order(a: &Value, b: &Value, desc: bool) -> Ordering {
    let by = match (a.is_null(), b.is_null()) {
        (true, true) => Ordering::Equal,
        (true, false) => Ordering::Greater,
        (false, true) => Ordering::Less,
        _ => a.compare(b),
    };
    if desc { by.reverse() } else { by }
}

/// A column as the result names it, keeping its key icon from the catalog.
pub fn out_column(def: &super::catalog::ColumnDef, alias: Option<&String>) -> OutColumn {
    OutColumn {
        name: alias.cloned().unwrap_or_else(|| def.name.to_owned()),
        ty: def.ty,
        key: def.key,
    }
}
