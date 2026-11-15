//! What the `analytics` database contains: two schemas of tables, views, functions and indexes.

use super::value::Type;

/// How a column takes part in a key.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Key {
    None,
    Primary,
    /// A foreign key, and the column it references.
    Foreign(&'static str),
}

pub struct ColumnDef {
    pub name: &'static str,
    pub ty: Type,
    pub key: Key,
}

const fn col(name: &'static str, ty: Type) -> ColumnDef {
    ColumnDef {
        name,
        ty,
        key: Key::None,
    }
}

const fn pk(name: &'static str, ty: Type) -> ColumnDef {
    ColumnDef {
        name,
        ty,
        key: Key::Primary,
    }
}

const fn fk(name: &'static str, ty: Type, to: &'static str) -> ColumnDef {
    ColumnDef {
        name,
        ty,
        key: Key::Foreign(to),
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RelKind {
    Table,
    View,
}

pub struct RelationDef {
    pub schema: &'static str,
    pub name: &'static str,
    pub kind: RelKind,
    pub columns: &'static [ColumnDef],
}

/// `users`, or `billing.invoices` outside the search path: a name as a query writes it.
pub fn qualified(schema: &str, name: &str) -> String {
    if schema == SEARCH_PATH {
        name.to_owned()
    } else {
        format!("{schema}.{name}")
    }
}

impl RelationDef {
    pub fn qualified(&self) -> String {
        qualified(self.schema, self.name)
    }

    pub fn column(&self, name: &str) -> Option<usize> {
        self.columns.iter().position(|c| c.name == name)
    }
}

pub struct FunctionDef {
    pub schema: &'static str,
    pub name: &'static str,
    pub args: &'static str,
    pub returns: &'static str,
}

pub struct IndexDef {
    pub schema: &'static str,
    pub name: &'static str,
    pub table: &'static str,
    pub columns: &'static [&'static str],
    pub unique: bool,
}

const fn rel(
    schema: &'static str,
    name: &'static str,
    kind: RelKind,
    columns: &'static [ColumnDef],
) -> RelationDef {
    RelationDef {
        schema,
        name,
        kind,
        columns,
    }
}

const fn func(
    schema: &'static str,
    name: &'static str,
    args: &'static str,
    returns: &'static str,
) -> FunctionDef {
    FunctionDef {
        schema,
        name,
        args,
        returns,
    }
}

const fn index(
    schema: &'static str,
    name: &'static str,
    table: &'static str,
    columns: &'static [&'static str],
    unique: bool,
) -> IndexDef {
    IndexDef {
        schema,
        name,
        table,
        columns,
        unique,
    }
}

pub const DATABASE: &str = "analytics";
pub const HOST: &str = "pg-prod-eu-1";
pub const USER: &str = "maria";
pub const SERVER: &str = "PostgreSQL 16.4";
pub const SEARCH_PATH: &str = "public";
pub const SCHEMAS: [&str; 2] = ["public", "billing"];

use Type::{BigInt, Bool, Char, Date, Integer, Numeric, Text, Timestamptz, Uuid};

#[rustfmt::skip]
pub static RELATIONS: &[RelationDef] = &[
    rel("public", "users", RelKind::Table, &[
        pk("id", BigInt), col("email", Text), col("full_name", Text), col("country", Char(2)),
        fk("plan_id", Integer, "plans.id"), col("signed_up_at", Timestamptz),
        col("last_seen_at", Timestamptz), col("is_verified", Bool), col("referrer", Text),
    ]),
    rel("public", "events", RelKind::Table, &[
        pk("id", BigInt), fk("user_id", BigInt, "users.id"), col("name", Text),
        col("path", Text), col("duration_ms", Integer), col("created_at", Timestamptz),
    ]),
    rel("public", "sessions", RelKind::Table, &[
        pk("id", Uuid), fk("user_id", BigInt, "users.id"), col("device", Text),
        col("browser", Text), col("started_at", Timestamptz), col("ended_at", Timestamptz),
    ]),
    rel("public", "active_users", RelKind::View, &[
        col("id", BigInt), col("email", Text), col("country", Char(2)),
        col("last_seen_at", Timestamptz),
    ]),
    rel("public", "daily_signups", RelKind::View, &[
        col("day", Date), col("signups", BigInt), col("verified", BigInt),
    ]),
    rel("billing", "plans", RelKind::Table, &[
        pk("id", Integer), col("code", Text), col("name", Text), col("price", Numeric),
        col("interval", Text), col("seats", Integer),
    ]),
    rel("billing", "subscriptions", RelKind::Table, &[
        pk("id", BigInt), fk("user_id", BigInt, "users.id"), fk("plan_id", Integer, "plans.id"),
        col("status", Text), col("started_at", Timestamptz), col("canceled_at", Timestamptz),
        col("mrr", Numeric),
    ]),
    rel("billing", "invoices", RelKind::Table, &[
        pk("id", BigInt), fk("subscription_id", BigInt, "subscriptions.id"),
        col("number", Text), col("amount", Numeric), col("currency", Char(3)),
        col("status", Text), col("issued_at", Timestamptz), col("paid_at", Timestamptz),
    ]),
    rel("billing", "mrr_by_month", RelKind::View, &[
        col("month", Date), col("mrr", Numeric), col("new_subscriptions", BigInt),
        col("churned", BigInt),
    ]),
];

#[rustfmt::skip]
pub static FUNCTIONS: &[FunctionDef] = &[
    func("public", "user_ltv", "user_id bigint", "numeric"),
    func("public", "trial_days_left", "user_id bigint", "integer"),
    func("billing", "apply_coupon", "subscription_id bigint, code text", "void"),
    func("billing", "next_invoice_number", "", "text"),
];

#[rustfmt::skip]
pub static INDEXES: &[IndexDef] = &[
    index("public", "users_pkey", "users", &["id"], true),
    index("public", "users_email_key", "users", &["email"], true),
    index("public", "users_signed_up_at_idx", "users", &["signed_up_at"], false),
    index("public", "events_pkey", "events", &["id"], true),
    index("public", "events_user_id_created_at_idx", "events", &["user_id", "created_at"], false),
    index("public", "sessions_pkey", "sessions", &["id"], true),
    index("billing", "plans_pkey", "plans", &["id"], true),
    index("billing", "plans_code_key", "plans", &["code"], true),
    index("billing", "subscriptions_pkey", "subscriptions", &["id"], true),
    index("billing", "subscriptions_user_id_idx", "subscriptions", &["user_id"], false),
    index("billing", "invoices_pkey", "invoices", &["id"], true),
    index("billing", "invoices_status_issued_at_idx", "invoices", &["status", "issued_at"], false),
];

/// The relation a query names: qualified, or found on the search path.
pub fn relation(schema: Option<&str>, name: &str) -> Option<(usize, &'static RelationDef)> {
    let schema = schema.unwrap_or(SEARCH_PATH);
    RELATIONS
        .iter()
        .enumerate()
        .find(|(_, r)| r.schema == schema && r.name == name)
}

/// A relation of that name in another schema, for a hint.
pub fn elsewhere(name: &str) -> Option<&'static RelationDef> {
    RELATIONS.iter().find(|r| r.name == name)
}

/// The index whose leading column is `column` on this relation.
pub fn index_on(rel: &RelationDef, column: &str) -> Option<&'static IndexDef> {
    INDEXES
        .iter()
        .find(|i| i.schema == rel.schema && i.table == rel.name && i.columns[0] == column)
}

/// The tables, views, functions and indexes of one schema.
pub fn tables(schema: &str, kind: RelKind) -> impl Iterator<Item = &'static RelationDef> + '_ {
    RELATIONS
        .iter()
        .filter(move |r| r.schema == schema && r.kind == kind)
}
