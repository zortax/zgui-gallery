//! `SELECT` over one relation: filter, group, sort, limit and project.

use super::answer::{OutColumn, ResultSet};
use super::ast::{Item, Name, Select, SqlError};
use super::catalog::{RelationDef, index_on};
use super::database::Database;
use super::execute::{group_counts, order, out_column};
use super::plan::{PlanNode, build};
use super::resolve::{Test, column, table};
use super::value::{Type, Value};

pub struct Selected {
    pub rows: ResultSet,
    pub plan: PlanNode,
    /// How many rows were read.
    pub scanned: usize,
}

pub fn run_select(db: &Database, select: &Select) -> Result<Selected, SqlError> {
    let (index, rel) = table(select.schema.as_ref(), &select.table)?;
    let all = &db.relations[index];
    let tests = select
        .filter
        .iter()
        .map(|c| Test::new(rel, c))
        .collect::<Result<Vec<_>, _>>()?;
    let mut kept: Vec<&Vec<Value>> = all
        .iter()
        .filter(|row| tests.iter().all(|t| t.passes(row)))
        .collect();
    let grouped =
        !select.group.is_empty() || select.items.iter().any(|i| matches!(i, Item::Count(..)));

    let (columns, rows, groups) = if grouped {
        grouped_rows(rel, select, &kept)?
    } else {
        let keys = select
            .order
            .iter()
            .map(|o| Ok((sort_column(rel, select, &o.key)?, o.desc)))
            .collect::<Result<Vec<_>, SqlError>>()?;
        kept.sort_by(|a, b| {
            keys.iter()
                .map(|&(k, desc)| order(&a[k], &b[k], desc))
                .find(|o| o.is_ne())
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        let (columns, picks) = projection(rel, select)?;
        let take = select.limit.unwrap_or(usize::MAX);
        let rows = kept
            .iter()
            .take(take)
            .map(|row| picks.iter().map(|&p| row[p].clone()).collect())
            .collect();
        (columns, rows, 0)
    };
    let plan = build(
        select,
        rel,
        all.len(),
        estimate(kept.len(), &select.table.text),
        groups,
    );
    let scanned = scanned(select, rel, all.len(), kept.len(), &plan);
    Ok(Selected {
        rows: ResultSet {
            columns,
            rows,
            source: rel.qualified(),
        },
        plan,
        scanned,
    })
}

/// How many rows the server reads: an index lookup reads its matches, and a `LIMIT` the server
/// can stop early for reads only as far as it takes to find that many.
fn scanned(
    select: &Select,
    rel: &RelationDef,
    total: usize,
    kept: usize,
    plan: &PlanNode,
) -> usize {
    let mut scan = plan;
    while let Some(child) = scan.children.first() {
        scan = child;
    }
    let early = select.group.is_empty()
        && select
            .order
            .first()
            .is_none_or(|o| index_on(rel, &o.key.text).is_some());
    match select.limit {
        _ if scan
            .detail
            .first()
            .is_some_and(|d| d.starts_with("Index Cond")) =>
        {
            kept
        }
        Some(limit) if early => (limit * total / kept.max(1)).min(total),
        _ => total,
    }
}

/// The planner's guess at how many rows pass: near the truth, never exactly it.
fn estimate(actual: usize, salt: &str) -> usize {
    let wobble = 0.86 + (salt.len() % 7) as f64 * 0.045;
    ((actual as f64 * wobble).round() as usize).max(1)
}

/// The column an `ORDER BY` key names: an output alias first, then a column of the relation.
fn sort_column(rel: &RelationDef, select: &Select, key: &Name) -> Result<usize, SqlError> {
    let aliased = select.items.iter().find_map(|item| match item {
        Item::Column(name, Some(alias)) if *alias == key.text => Some(name),
        _ => None,
    });
    column(rel, aliased.unwrap_or(key))
}

/// The output columns, and which column of the relation each one is.
fn projection(
    rel: &RelationDef,
    select: &Select,
) -> Result<(Vec<OutColumn>, Vec<usize>), SqlError> {
    let mut columns = Vec::new();
    let mut picks = Vec::new();
    for item in &select.items {
        match item {
            Item::Star => {
                for (i, def) in rel.columns.iter().enumerate() {
                    columns.push(out_column(def, None));
                    picks.push(i);
                }
            }
            Item::Column(name, alias) => {
                let i = column(rel, name)?;
                columns.push(out_column(&rel.columns[i], alias.as_ref()));
                picks.push(i);
            }
            Item::Count(..) => {}
        }
    }
    Ok((columns, picks))
}

type Grouped = (Vec<OutColumn>, Vec<Vec<Value>>, usize);

fn grouped_rows(
    rel: &RelationDef,
    select: &Select,
    kept: &[&Vec<Value>],
) -> Result<Grouped, SqlError> {
    let keys = select
        .group
        .iter()
        .map(|g| column(rel, g))
        .collect::<Result<Vec<_>, _>>()?;
    let mut columns = Vec::new();
    // Each output column: `Some(k)` for the k-th group key, `None` for the count.
    let mut parts = Vec::new();
    for item in &select.items {
        match item {
            Item::Star => {
                return Err(SqlError::new(
                    format!(
                        "column \"{}.{}\" must appear in the GROUP BY clause or be used in an aggregate function",
                        rel.name, rel.columns[0].name
                    ),
                    0..6,
                ));
            }
            Item::Column(name, alias) => {
                let i = column(rel, name)?;
                let Some(k) = keys.iter().position(|&key| key == i) else {
                    return Err(SqlError::new(
                        format!(
                            "column \"{}.{}\" must appear in the GROUP BY clause or be used in an aggregate function",
                            rel.name, name.text
                        ),
                        name.at.clone(),
                    ));
                };
                columns.push(out_column(&rel.columns[i], alias.as_ref()));
                parts.push(Some(k));
            }
            Item::Count(_, alias) => {
                columns.push(OutColumn::new(
                    alias.as_deref().unwrap_or("count"),
                    Type::BigInt,
                ));
                parts.push(None);
            }
        }
    }
    let groups = if keys.is_empty() {
        vec![(Vec::new(), kept.len() as i64)]
    } else {
        group_counts(kept, &keys)
    };
    let count = groups.len();
    let mut rows: Vec<Vec<Value>> = groups
        .into_iter()
        .map(|(values, n)| {
            parts
                .iter()
                .map(|p| p.map_or(Value::Int(n), |k| values[k].clone()))
                .collect()
        })
        .collect();
    let mut sort = Vec::new();
    for o in &select.order {
        let at = columns.iter().position(|c| c.name == o.key.text).ok_or_else(|| {
            SqlError::new(
                format!("column \"{}.{}\" must appear in the GROUP BY clause or be used in an aggregate function", rel.name, o.key.text),
                o.key.at.clone(),
            )
        })?;
        sort.push((at, o.desc));
    }
    rows.sort_by(|a, b| {
        sort.iter()
            .map(|&(k, desc)| order(&a[k], &b[k], desc))
            .find(|o| o.is_ne())
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    rows.truncate(select.limit.unwrap_or(usize::MAX));
    Ok((columns, rows, count))
}
