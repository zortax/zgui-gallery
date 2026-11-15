//! The plan Postgres would choose, with its cost estimates, as `EXPLAIN` prints it.

use super::ast::{Cond, Item, Literal, Op, Select};
use super::catalog::{RelationDef, index_on};
use super::value::Type;

#[derive(Clone, PartialEq, Debug)]
pub struct PlanNode {
    pub label: String,
    pub detail: Vec<String>,
    pub startup: f64,
    pub total: f64,
    pub rows: u64,
    pub width: u32,
    pub children: Vec<PlanNode>,
}

impl PlanNode {
    fn leaf(label: String, startup: f64, total: f64, rows: u64, width: u32) -> Self {
        Self {
            label,
            detail: Vec::new(),
            startup,
            total,
            rows,
            width,
            children: Vec::new(),
        }
    }

    /// The node over one child.
    fn over(label: &str, child: Self, startup: f64, total: f64, rows: u64) -> Self {
        let width = child.width;
        Self {
            children: vec![child],
            ..Self::leaf(label.to_owned(), startup, total, rows, width)
        }
    }

    fn with(mut self, detail: String) -> Self {
        self.detail.push(detail);
        self
    }
}

/// How many bytes a value of the type takes, as the planner guesses.
fn width(ty: Type) -> u32 {
    match ty {
        Type::BigInt | Type::Timestamptz | Type::Numeric => 8,
        Type::Integer | Type::Date => 4,
        Type::Text => 22,
        Type::Char(n) => u32::from(n) + 1,
        Type::Bool => 1,
        Type::Uuid => 16,
    }
}

/// The condition as `EXPLAIN` prints it: `(country = 'DE'::bpchar)`.
pub fn condition(cond: &Cond, ty: Type) -> String {
    let column = &cond.column.text;
    let cast = match ty {
        Type::Char(_) => "::bpchar",
        Type::Text => "::text",
        Type::Timestamptz => "::timestamp with time zone",
        _ => "",
    };
    match (&cond.value, cond.op) {
        (_, Op::IsNull | Op::IsNotNull) => format!("({column} {})", cond.op.sql()),
        (Literal::Bool(true), Op::Eq) => column.clone(),
        (Literal::Bool(false), Op::Eq) => format!("(NOT {column})"),
        (Literal::Number(n), op) => format!("({column} {} {n})", op.sql()),
        (Literal::Text(s), op) => format!("({column} {} '{s}'{cast})", op.sql()),
        (value, op) => format!("({column} {} {value:?})", op.sql()),
    }
}

/// The plan for `select` over `rel`, which holds `total` rows of which `kept` pass the filter
/// and `groups` distinct groups remain.
pub fn build(
    select: &Select,
    rel: &RelationDef,
    total: usize,
    kept: usize,
    groups: usize,
) -> PlanNode {
    let (n, kept) = (total as f64, kept.max(1) as f64);
    let row_width: u32 = rel.columns.iter().map(|c| width(c.ty)).sum();
    let ty_of = |cond: &Cond| {
        rel.column(&cond.column.text)
            .map_or(Type::Text, |i| rel.columns[i].ty)
    };
    let filters: Vec<String> = select
        .filter
        .iter()
        .map(|c| condition(c, ty_of(c)))
        .collect();

    // An index serves an equality or range on its leading column, or, under a LIMIT with no
    // grouping, the order the query asks for.
    let indexed = select.filter.iter().position(|c| {
        index_on(rel, &c.column.text).is_some()
            && !matches!(
                c.op,
                Op::Like | Op::ILike | Op::Ne | Op::IsNull | Op::IsNotNull
            )
    });
    let ordered_by = select
        .order
        .first()
        .filter(|_| select.limit.is_some() && select.group.is_empty() && indexed.is_none());
    let order_index = ordered_by.and_then(|o| index_on(rel, &o.key.text));

    // The scan, and the condition its index serves, if any; every other condition filters.
    let (label, startup, total, served) = if let Some(at) = indexed {
        let index = index_on(rel, &select.filter[at].column.text).map_or("", |i| i.name);
        let label = format!("Index Scan using {index} on {}", rel.name);
        (label, 0.29, 0.29 + kept * 0.42 + 4.0, Some(at))
    } else if let (Some(order), Some(index)) = (ordered_by, order_index) {
        let backward = if order.desc { " Backward" } else { "" };
        let label = format!("Index Scan{backward} using {} on {}", index.name, rel.name);
        (label, 0.29, 0.29 + n * 0.52, None)
    } else {
        let pages = (n * f64::from(row_width) / 8192.0).ceil().max(1.0);
        let per_row = 0.01 + 0.0025 * filters.len() as f64;
        (
            format!("Seq Scan on {}", rel.name),
            0.0,
            pages + n * per_row,
            None,
        )
    };
    let mut node = PlanNode::leaf(label, startup, total, kept as u64, row_width);
    if let Some(at) = served {
        node = node.with(format!("Index Cond: {}", filters[at]));
    }
    for (i, filter) in filters.iter().enumerate() {
        if Some(i) != served {
            node = node.with(format!("Filter: {filter}"));
        }
    }
    if !select.group.is_empty() {
        let keys: Vec<&str> = select.group.iter().map(|g| g.text.as_str()).collect();
        let startup = node.total + kept * 0.0125;
        node = PlanNode::over(
            "HashAggregate",
            node,
            startup,
            startup + groups as f64 * 0.01,
            groups as u64,
        )
        .with(format!("Group Key: {}", keys.join(", ")));
    }
    if !select.order.is_empty() && order_index.is_none() {
        let rows = node.rows as f64;
        let startup = node.total + rows * rows.max(2.0).log2() * 0.005;
        // A key that names `count(*)` by its alias sorts by the aggregate.
        let counted = |name: &str| {
            select
                .items
                .iter()
                .any(|i| matches!(i, Item::Count(_, Some(a)) if a == name))
        };
        let keys: Vec<String> = select
            .order
            .iter()
            .map(|o| {
                let key = if counted(&o.key.text) {
                    "(count(*))".to_owned()
                } else {
                    o.key.text.clone()
                };
                format!("{key}{}", if o.desc { " DESC" } else { "" })
            })
            .collect();
        let r = node.rows;
        node = PlanNode::over("Sort", node, startup, startup + rows * 0.01, r)
            .with(format!("Sort Key: {}", keys.join(", ")));
    }
    if let Some(limit) = select.limit {
        let rows = (limit as u64).min(node.rows);
        let share = rows as f64 / node.rows.max(1) as f64;
        let total = node.startup + (node.total - node.startup) * share;
        node = PlanNode::over("Limit", node.clone(), node.startup, total, rows);
    }
    node
}

/// One line of the plan as the Plan tab lists it.
#[derive(Clone, PartialEq, Debug)]
pub struct PlanRow {
    pub depth: usize,
    pub node: PlanNode,
    /// The node's own share of the root's cost, and its share including its children.
    pub own: f64,
    pub whole: f64,
}

pub fn rows(root: &PlanNode) -> Vec<PlanRow> {
    fn walk(node: &PlanNode, depth: usize, root: f64, out: &mut Vec<PlanRow>) {
        let below: f64 = node.children.iter().map(|c| c.total).sum();
        out.push(PlanRow {
            depth,
            node: PlanNode {
                children: Vec::new(),
                ..node.clone()
            },
            own: ((node.total - below).max(0.0) / root).clamp(0.0, 1.0),
            whole: (node.total / root).clamp(0.0, 1.0),
        });
        for child in &node.children {
            walk(child, depth + 1, root, out);
        }
    }
    let mut out = Vec::new();
    walk(root, 0, root.total.max(0.01), &mut out);
    out
}
