//! Statements the sandbox answers from a table of its own rather than by parsing them.

use super::answer::{Answer, OutColumn, ResultSet};
use super::catalog::{DATABASE, SEARCH_PATH, SERVER, USER};
use super::clock::NOW;
use super::data::REVENUE_SQL;
use super::database::database;
use super::lexer::statement_at;
use super::plan::PlanNode;
use super::value::{Type, Value};

/// The statement folded to lower case, its blanks and comments collapsed, without its `;`.
pub fn fingerprint(sql: &str) -> String {
    let without_comments: String = sql
        .lines()
        .map(|line| line.split("--").next().unwrap_or(""))
        .collect::<Vec<_>>()
        .join(" ");
    without_comments
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .trim_end_matches(';')
        .trim()
        .to_lowercase()
}

const KEYS: &[(&str, &str)] = &[
    ("select version()", "version"),
    ("select now()", "now"),
    ("select current_user", "user"),
    ("select current_database()", "database"),
    ("select 1", "one"),
    ("show server_version", "show:server_version"),
    ("show search_path", "show:search_path"),
    ("show transaction_isolation", "show:transaction_isolation"),
    ("show timezone", "show:timezone"),
];

pub fn key(sql: &str) -> Option<&'static str> {
    let print = fingerprint(sql);
    let report = statement_at(REVENUE_SQL, 0)
        .map(|r| &REVENUE_SQL[r])
        .unwrap_or_default();
    if print == fingerprint(report) {
        return Some("revenue");
    }
    KEYS.iter()
        .find(|(text, _)| *text == print)
        .map(|(_, key)| *key)
}

fn one(column: &str, ty: Type, value: Value) -> ResultSet {
    ResultSet {
        columns: vec![OutColumn::new(column, ty)],
        rows: vec![vec![value]],
        source: column.to_owned(),
    }
}

pub fn answer(key: &str) -> Answer {
    let rows = match key {
        "version" => one(
            "version",
            Type::Text,
            Value::text(&format!(
                "{SERVER} on x86_64-pc-linux-gnu, compiled by gcc (Debian 12.2.0-14) 12.2.0, 64-bit"
            )),
        ),
        "now" => one("now", Type::Timestamptz, Value::Time(NOW)),
        "user" => one("current_user", Type::Text, Value::text(USER)),
        "database" => one("current_database", Type::Text, Value::text(DATABASE)),
        "one" => one("?column?", Type::Integer, Value::Int(1)),
        "show:server_version" => one(
            "server_version",
            Type::Text,
            Value::text("16.4 (Debian 16.4-1.pgdg120+1)"),
        ),
        "show:search_path" => one(
            "search_path",
            Type::Text,
            Value::text(&format!("\"$user\", {SEARCH_PATH}")),
        ),
        "show:transaction_isolation" => one(
            "transaction_isolation",
            Type::Text,
            Value::text("read committed"),
        ),
        "show:timezone" => one("TimeZone", Type::Text, Value::text("UTC")),
        _ => revenue(),
    };
    let tag = if key.starts_with("show:") {
        "SHOW".to_owned()
    } else {
        format!("SELECT {}", rows.rows.len())
    };
    Answer {
        rows: Some(rows),
        plan: None,
        tag,
        notices: Vec::new(),
    }
}

/// The revenue report: live subscriptions joined to their plans, grouped by plan, largest first.
fn revenue() -> ResultSet {
    let db = database();
    let (plans, subs) = (&db.relations[5], &db.relations[6]);
    let cents = |row: &Vec<Value>| if let Value::Money(c) = row[6] { c } else { 0 };
    let mut rows: Vec<Vec<Value>> = plans
        .iter()
        .filter_map(|plan| {
            let live: Vec<&Vec<Value>> = subs
                .iter()
                .filter(|s| {
                    s[2] == plan[0] && matches!(&s[3], Value::Text(t) if &**t != "canceled")
                })
                .collect();
            if live.is_empty() {
                return None;
            }
            let mrr: i64 = live.iter().map(|s| cents(s)).sum();
            let due = live
                .iter()
                .filter(|s| matches!(&s[3], Value::Text(t) if &**t == "past_due"))
                .count();
            Some(vec![
                plan[2].clone(),
                Value::Int(live.len() as i64),
                Value::Money(mrr),
                Value::Money(mrr / live.len() as i64),
                Value::Int(due as i64),
            ])
        })
        .collect();
    rows.sort_by(|a, b| b[2].compare(&a[2]));
    ResultSet {
        columns: vec![
            OutColumn::new("plan", Type::Text),
            OutColumn::new("subscribers", Type::BigInt),
            OutColumn::new("mrr", Type::Numeric),
            OutColumn::new("arpu", Type::Numeric),
            OutColumn::new("past_due", Type::BigInt),
        ],
        rows,
        source: "revenue".to_owned(),
    }
}

/// The plans of the canned statements: a join for the report, a bare `Result` for the rest.
pub fn plan(key: &str) -> PlanNode {
    let node = |label: &str,
                startup: f64,
                total: f64,
                rows: u64,
                width: u32,
                detail: &[&str],
                children: Vec<PlanNode>| PlanNode {
        label: label.to_owned(),
        detail: detail.iter().map(|d| (*d).to_owned()).collect(),
        startup,
        total,
        rows,
        width,
        children,
    };
    if key != "revenue" {
        return node("Result", 0.0, 0.01, 1, 32, &[], Vec::new());
    }
    let subs = node(
        "Seq Scan on subscriptions s",
        0.0,
        81.65,
        3_402,
        14,
        &["Filter: (status <> 'canceled'::text)"],
        Vec::new(),
    );
    let plans = node("Seq Scan on plans p", 0.0, 1.04, 4, 36, &[], Vec::new());
    let hash = node(
        "Hash",
        1.04,
        1.04,
        4,
        36,
        &["Buckets: 1024  Batches: 1"],
        vec![plans],
    );
    let join = node(
        "Hash Join",
        1.09,
        93.43,
        3_402,
        42,
        &["Hash Cond: (s.plan_id = p.id)"],
        vec![subs, hash],
    );
    let agg = node(
        "HashAggregate",
        135.95,
        136.01,
        4,
        108,
        &["Group Key: p.name"],
        vec![join],
    );
    node(
        "Sort",
        136.07,
        136.08,
        4,
        108,
        &["Sort Key: (sum(s.mrr)) DESC"],
        vec![agg],
    )
}
