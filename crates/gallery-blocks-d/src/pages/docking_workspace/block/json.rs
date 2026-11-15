//! The layout written out as JSON, line by line and token by token, so the Layout panel can
//! colour it without parsing it again.

use super::layout::Layout;
use super::presets::Preset;
use super::tree::Node;

/// What a piece of a line is, for its colour.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Tok {
    Punct,
    Key,
    Str,
    Num,
    Lit,
}

/// One line: how deep it is indented, and its pieces.
#[derive(Clone, PartialEq, Debug)]
pub struct Line {
    pub depth: usize,
    pub parts: Vec<(Tok, String)>,
}

type Parts = Vec<(Tok, String)>;

pub fn lines(layout: &Layout, preset: Preset, modified: bool) -> Vec<Line> {
    let mut out = Vec::new();
    let mut put = |depth: usize, mut parts: Parts| {
        if let Some((_, text)) = parts.last_mut() {
            text.truncate(text.trim_end().len());
        }
        out.push(Line { depth, parts });
    };
    put(0, vec![punct("{")]);
    put(1, field("preset", vec![string(preset.key())], false));
    put(
        1,
        field(
            "modified",
            vec![lit(if modified { "true" } else { "false" })],
            false,
        ),
    );
    let maximized = layout
        .maximized
        .map_or_else(|| lit("null"), |id| num(id.to_string()));
    put(1, field("maximized", vec![maximized], false));
    match &layout.root {
        Some(root) => node(&mut put, 1, key("root"), root, false),
        None => put(1, field("root", vec![lit("null")], false)),
    }
    if layout.floats.is_empty() {
        put(1, field("floating", vec![punct("[]")], false));
    } else {
        put(1, [key("floating"), vec![punct("[")]].concat());
        for (index, float) in layout.floats.iter().enumerate() {
            let last = index + 1 == layout.floats.len();
            let mut parts = vec![punct("{ ")];
            parts.extend(field("stack", vec![num(float.stack.id.to_string())], false));
            for (name, value) in [
                ("x", float.x),
                ("y", float.y),
                ("w", float.w),
                ("h", float.h),
            ] {
                parts.extend(field(name, vec![num(format!("{value:.0}"))], false));
            }
            parts.extend(field(
                "tabs",
                list(float.stack.tabs.iter().map(|p| p.key())),
                true,
            ));
            parts.push(punct(" }"));
            parts.extend(comma(last));
            put(2, parts);
        }
        put(1, vec![punct("],")]);
    }
    put(
        1,
        field("windows", list(layout.popped.iter().map(|p| p.key())), true),
    );
    put(0, vec![punct("}")]);
    out
}

/// A node, its key (if it has one) in front: a stack on one line, a split over several.
fn node(put: &mut impl FnMut(usize, Parts), depth: usize, prefix: Parts, node: &Node, last: bool) {
    match node {
        Node::Stack(stack) => {
            let mut parts = prefix;
            parts.push(punct("{ "));
            parts.extend(field("stack", vec![num(stack.id.to_string())], false));
            parts.extend(field("active", vec![string(stack.active.key())], false));
            parts.extend(field(
                "tabs",
                list(stack.tabs.iter().map(|p| p.key())),
                true,
            ));
            parts.push(punct(" }"));
            parts.extend(comma(last));
            put(depth, parts);
        }
        Node::Split {
            id,
            axis,
            children,
            sizes,
        } => {
            put(depth, [prefix, vec![punct("{")]].concat());
            let mut head = field("split", vec![string(axis.key())], false);
            head.extend(field("id", vec![num(id.to_string())], false));
            put(depth + 1, head);
            let mut shares = vec![punct("[")];
            for (index, size) in sizes.iter().enumerate() {
                shares.push(num(format!("{size:.3}")));
                if index + 1 < sizes.len() {
                    shares.push(punct(", "));
                }
            }
            shares.push(punct("]"));
            put(depth + 1, field("sizes", shares, false));
            put(depth + 1, [key("children"), vec![punct("[")]].concat());
            for (index, child) in children.iter().enumerate() {
                self::node(
                    put,
                    depth + 2,
                    Vec::new(),
                    child,
                    index + 1 == children.len(),
                );
            }
            put(depth + 1, vec![punct("]")]);
            put(depth, [vec![punct("}")], comma(last)].concat());
        }
    }
}

fn key(name: &str) -> Parts {
    vec![(Tok::Key, format!("\"{name}\"")), punct(": ")]
}

/// `"name": value`, with a comma unless it is the last field.
fn field(name: &str, value: Parts, last: bool) -> Parts {
    let mut parts = key(name);
    parts.extend(value);
    if !last {
        parts.push(punct(", "));
    }
    parts
}

fn list<'a>(items: impl Iterator<Item = &'a str>) -> Parts {
    let mut parts = vec![punct("[")];
    for (index, item) in items.enumerate() {
        if index > 0 {
            parts.push(punct(", "));
        }
        parts.push(string(item));
    }
    parts.push(punct("]"));
    parts
}

fn comma(last: bool) -> Parts {
    if last { Vec::new() } else { vec![punct(",")] }
}

fn punct(text: &str) -> (Tok, String) {
    (Tok::Punct, text.to_owned())
}

fn string(text: &str) -> (Tok, String) {
    (Tok::Str, format!("\"{text}\""))
}

fn num(text: String) -> (Tok, String) {
    (Tok::Num, text)
}

fn lit(text: &str) -> (Tok, String) {
    (Tok::Lit, text.to_owned())
}
