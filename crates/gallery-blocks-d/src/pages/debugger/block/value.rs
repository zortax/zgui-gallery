use std::sync::Arc;

/// A value of the program as the debugger reads it out of memory: what it is, and its type.
#[derive(Clone, PartialEq, Debug)]
pub struct Typed {
    pub ty: Arc<str>,
    pub value: Value,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Value {
    Int(i64),
    Char(char),
    Bool(bool),
    Str(Arc<str>),
    /// A struct, or an enum variant with fields; `tuple` when the fields are numbered.
    Record {
        name: Arc<str>,
        fields: Arc<[(Arc<str>, Typed)]>,
        tuple: bool,
    },
    /// A variant without fields, such as `LParen` or `None`.
    Unit(Arc<str>),
    /// A `Vec`, a slice or an array.
    Seq(Arc<[Typed]>),
    /// A map with string keys, in the order the program inserted them.
    Map(Arc<[(Arc<str>, Typed)]>),
}

/// How a value's text is coloured.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tone {
    Number,
    Text,
    Keyword,
    Plain,
}

impl Tone {
    pub fn name(self) -> &'static str {
        match self {
            Tone::Number => "number",
            Tone::Text => "string",
            Tone::Keyword => "keyword",
            Tone::Plain => "plain",
        }
    }
}

impl Typed {
    pub fn new(ty: &str, value: Value) -> Self {
        Self {
            ty: ty.into(),
            value,
        }
    }

    pub fn int(ty: &str, n: i64) -> Self {
        Self::new(ty, Value::Int(n))
    }

    pub fn char(c: char) -> Self {
        Self::new("char", Value::Char(c))
    }

    pub fn bool(b: bool) -> Self {
        Self::new("bool", Value::Bool(b))
    }

    pub fn str(ty: &str, s: &str) -> Self {
        Self::new(ty, Value::Str(s.into()))
    }

    pub fn record(ty: &str, name: &str, fields: Vec<(&str, Typed)>) -> Self {
        let fields: Vec<_> = fields.into_iter().map(|(n, v)| (n.into(), v)).collect();
        Self::new(
            ty,
            Value::Record {
                name: name.into(),
                fields: fields.into(),
                tuple: false,
            },
        )
    }

    pub fn tuple(ty: &str, name: &str, fields: Vec<Typed>) -> Self {
        let fields: Vec<_> = fields
            .into_iter()
            .enumerate()
            .map(|(n, v)| (n.to_string().into(), v))
            .collect();
        Self::new(
            ty,
            Value::Record {
                name: name.into(),
                fields: fields.into(),
                tuple: true,
            },
        )
    }

    pub fn unit(ty: &str, name: &str) -> Self {
        Self::new(ty, Value::Unit(name.into()))
    }

    pub fn seq(ty: &str, items: Vec<Typed>) -> Self {
        Self::new(ty, Value::Seq(items.into()))
    }

    pub fn map(ty: &str, entries: Vec<(String, Typed)>) -> Self {
        let entries: Vec<_> = entries.into_iter().map(|(k, v)| (k.into(), v)).collect();
        Self::new(ty, Value::Map(entries.into()))
    }

    /// The same value seen through a reference or a box: only the type changes.
    pub fn as_ty(&self, ty: &str) -> Self {
        Self::new(ty, self.value.clone())
    }

    /// The one-line text a variables row, a watch and an inline value show.
    pub fn summary(&self) -> String {
        let mut out = String::new();
        write_value(&self.value, 0, &mut out);
        out
    }

    pub fn tone(&self) -> Tone {
        match self.value {
            Value::Int(_) => Tone::Number,
            Value::Char(_) | Value::Str(_) => Tone::Text,
            Value::Bool(_) => Tone::Keyword,
            _ => Tone::Plain,
        }
    }

    /// What a variables row shows under this one when it is opened.
    pub fn children(&self) -> Vec<(Arc<str>, Typed)> {
        match &self.value {
            Value::Record { fields, .. } => fields.to_vec(),
            Value::Seq(items) => items
                .iter()
                .enumerate()
                .map(|(n, v)| (format!("[{n}]").into(), v.clone()))
                .collect(),
            Value::Map(entries) => entries
                .iter()
                .map(|(k, v)| (format!("[{k:?}]").into(), v.clone()))
                .collect(),
            _ => Vec::new(),
        }
    }

    pub fn has_children(&self) -> bool {
        match &self.value {
            Value::Record { fields, .. } => !fields.is_empty(),
            Value::Seq(items) => !items.is_empty(),
            Value::Map(entries) => !entries.is_empty(),
            _ => false,
        }
    }
}

/// How many items of a sequence or a map a summary lists before it says "…".
const PREVIEW: usize = 4;

fn write_value(value: &Value, depth: usize, out: &mut String) {
    match value {
        Value::Int(n) => out.push_str(&n.to_string()),
        Value::Char(c) => out.push_str(&format!("{c:?}")),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Str(s) => out.push_str(&format!("{s:?}")),
        Value::Unit(name) => out.push_str(name),
        Value::Record {
            name,
            fields,
            tuple,
        } => {
            out.push_str(name);
            if depth >= 2 {
                out.push_str(if *tuple { "(…)" } else { " {…}" });
                return;
            }
            if *tuple {
                out.push('(');
                for (n, (_, field)) in fields.iter().enumerate() {
                    if n > 0 {
                        out.push_str(", ");
                    }
                    write_value(&field.value, depth + 1, out);
                }
                out.push(')');
            } else {
                out.push_str(" { ");
                for (n, (label, field)) in fields.iter().enumerate() {
                    if n > 0 {
                        out.push_str(", ");
                    }
                    out.push_str(label);
                    out.push_str(": ");
                    write_value(&field.value, depth + 1, out);
                }
                out.push_str(" }");
            }
        }
        Value::Seq(items) => {
            if depth >= 2 {
                out.push_str(&format!("[…{}]", items.len()));
                return;
            }
            out.push('[');
            for (n, item) in items.iter().take(PREVIEW).enumerate() {
                if n > 0 {
                    out.push_str(", ");
                }
                write_value(&item.value, depth + 1, out);
            }
            if items.len() > PREVIEW {
                out.push_str(&format!(", …{} more", items.len() - PREVIEW));
            }
            out.push(']');
        }
        Value::Map(entries) => {
            if depth >= 2 {
                out.push_str(&format!("{{…{}}}", entries.len()));
                return;
            }
            out.push('{');
            for (n, (key, item)) in entries.iter().take(PREVIEW).enumerate() {
                if n > 0 {
                    out.push_str(", ");
                }
                out.push_str(&format!("{key:?}: "));
                write_value(&item.value, depth + 1, out);
            }
            out.push('}');
        }
    }
}
