//! The database explorer's nodes, built once from the catalog in depth-first order.

use super::catalog::{
    DATABASE, FUNCTIONS, INDEXES, Key, RelKind, SCHEMAS, SERVER, qualified, tables,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Database,
    Schema,
    Folder,
    Table,
    View,
    Column(Key),
    Function,
    Index { unique: bool },
}

#[derive(Clone, PartialEq, Debug)]
pub struct Entry {
    pub parent: Option<usize>,
    pub depth: usize,
    pub kind: Kind,
    pub label: String,
    /// Shown muted after the label: a type, a count, a signature.
    pub detail: String,
    /// What a double-click types into the editor.
    pub insert: String,
    pub has_children: bool,
}

/// Adds a node under `parent` and returns its index. Double-clicking it types its label.
fn push(out: &mut Vec<Entry>, parent: Option<usize>, kind: Kind, label: &str) -> usize {
    let depth = parent.map_or(0, |p| out[p].depth + 1);
    if let Some(p) = parent {
        out[p].has_children = true;
    }
    out.push(Entry {
        parent,
        depth,
        kind,
        label: label.to_owned(),
        detail: String::new(),
        insert: label.to_owned(),
        has_children: false,
    });
    out.len() - 1
}

pub fn entries() -> Vec<Entry> {
    let mut out = Vec::new();
    let db = push(&mut out, None, Kind::Database, DATABASE);
    out[db].detail = SERVER.to_owned();
    for schema in SCHEMAS {
        let s = push(&mut out, Some(db), Kind::Schema, schema);
        for (folder, kind) in [("Tables", RelKind::Table), ("Views", RelKind::View)] {
            let f = push(&mut out, Some(s), Kind::Folder, folder);
            out[f].detail = tables(schema, kind).count().to_string();
            for rel in tables(schema, kind) {
                let node = if kind == RelKind::Table {
                    Kind::Table
                } else {
                    Kind::View
                };
                let r = push(&mut out, Some(f), node, rel.name);
                out[r].insert = rel.qualified();
                for column in rel.columns {
                    let c = push(&mut out, Some(r), Kind::Column(column.key), column.name);
                    out[c].detail = match column.key {
                        Key::Foreign(to) => format!("→ {to}"),
                        _ => column.ty.name(),
                    };
                }
            }
        }
        let functions: Vec<_> = FUNCTIONS.iter().filter(|f| f.schema == schema).collect();
        let f = push(&mut out, Some(s), Kind::Folder, "Functions");
        out[f].detail = functions.len().to_string();
        for function in functions {
            let n = push(&mut out, Some(f), Kind::Function, function.name);
            out[n].detail = format!("({}) → {}", function.args, function.returns);
            out[n].insert = format!("{}()", qualified(schema, function.name));
        }
        let indexes: Vec<_> = INDEXES.iter().filter(|i| i.schema == schema).collect();
        let f = push(&mut out, Some(s), Kind::Folder, "Indexes");
        out[f].detail = indexes.len().to_string();
        for index in indexes {
            let unique = index.unique;
            let n = push(&mut out, Some(f), Kind::Index { unique }, index.name);
            out[n].detail = format!("{} ({})", index.table, index.columns.join(", "));
        }
    }
    out
}

impl Entry {
    /// Whether "Select top 100" applies.
    pub fn is_relation(&self) -> bool {
        matches!(self.kind, Kind::Table | Kind::View)
    }

    /// Whether a double-click types the name rather than opening the node.
    pub fn inserts(&self) -> bool {
        !matches!(self.kind, Kind::Database | Kind::Schema | Kind::Folder)
    }
}
