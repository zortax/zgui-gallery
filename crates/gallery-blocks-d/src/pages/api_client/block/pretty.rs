//! The response body as the Pretty view shows it: indented JSON with folded objects and arrays
//! written as a one-line summary. The printer knows what every token is as it writes it, so it
//! hands the editor its colours along with its text.

use std::collections::BTreeSet;

use zgui_editor::syntax::LineSpan;

use super::json::{Json, quoted};

/// The capture names, in the order a span's index counts into.
pub const CAPTURES: [&str; 6] = [
    "property",
    "string",
    "number",
    "boolean",
    "punctuation",
    "comment",
];

/// A line that opens an object or an array, which its gutter mark folds and unfolds: the line,
/// the byte in it where the bracket is, and the container's number in document order.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Fold {
    pub line: usize,
    pub col: usize,
    pub node: usize,
    pub folded: bool,
}

#[derive(Clone, Default, Debug)]
pub struct Printed {
    pub text: String,
    pub lines: Vec<Vec<LineSpan>>,
    pub folds: Vec<Fold>,
}

/// Prints `value`, with the containers in `folded` (numbered in document order) on one line.
pub fn print(value: &Json, folded: &BTreeSet<usize>) -> Printed {
    let mut p = Printer {
        out: Printed::default(),
        line: String::new(),
        spans: Vec::new(),
        folded,
        next: 0,
    };
    p.value(value, 0);
    p.newline();
    p.out.text.pop();
    p.out
}

/// How many containers `value` holds, itself included: the folds Collapse all closes.
pub fn containers(value: &Json) -> usize {
    match value {
        Json::Arr(items) if !items.is_empty() => 1 + items.iter().map(containers).sum::<usize>(),
        Json::Obj(fields) if !fields.is_empty() => {
            1 + fields.iter().map(|(_, v)| containers(v)).sum::<usize>()
        }
        _ => 0,
    }
}

struct Printer<'a> {
    out: Printed,
    line: String,
    spans: Vec<LineSpan>,
    folded: &'a BTreeSet<usize>,
    next: usize,
}

impl Printer<'_> {
    fn put(&mut self, text: &str, capture: Option<u16>) {
        let start = self.line.len() as u32;
        self.line.push_str(text);
        if let Some(cap) = capture {
            self.spans.push((start, self.line.len() as u32, cap));
        }
    }

    fn newline(&mut self) {
        self.out.text.push_str(&self.line);
        self.out.text.push('\n');
        self.out.lines.push(std::mem::take(&mut self.spans));
        self.line.clear();
    }

    fn indent(&mut self, depth: usize) {
        self.line.push_str(&"  ".repeat(depth));
    }

    fn value(&mut self, value: &Json, depth: usize) {
        match value {
            Json::Null => self.put("null", Some(3)),
            Json::Bool(b) => self.put(if *b { "true" } else { "false" }, Some(3)),
            Json::Num(n) => self.put(n, Some(2)),
            Json::Str(s) => self.put(&quoted(s), Some(1)),
            Json::Arr(items) if items.is_empty() => self.put("[]", Some(4)),
            Json::Obj(fields) if fields.is_empty() => self.put("{}", Some(4)),
            Json::Arr(items) => {
                let noun = if items.len() == 1 { "item" } else { "items" };
                if self.open(
                    "[",
                    "]",
                    &format!("{} {noun}", items.len()),
                    containers(value) - 1,
                ) {
                    for (i, item) in items.iter().enumerate() {
                        self.indent(depth + 1);
                        self.value(item, depth + 1);
                        self.comma(i + 1 < items.len());
                    }
                    self.close("]", depth);
                }
            }
            Json::Obj(fields) => {
                let noun = if fields.len() == 1 { "key" } else { "keys" };
                if self.open(
                    "{",
                    "}",
                    &format!("{} {noun}", fields.len()),
                    containers(value) - 1,
                ) {
                    for (i, (key, item)) in fields.iter().enumerate() {
                        self.indent(depth + 1);
                        self.put(&quoted(key), Some(0));
                        self.put(": ", Some(4));
                        self.value(item, depth + 1);
                        self.comma(i + 1 < fields.len());
                    }
                    self.close("}", depth);
                }
            }
        }
    }

    /// Opens a container, or writes it folded. Returns whether its contents follow.
    fn open(&mut self, open: &str, close: &str, summary: &str, inside: usize) -> bool {
        let node = self.next;
        self.next += 1;
        let folded = self.folded.contains(&node);
        self.out.folds.push(Fold {
            line: self.out.lines.len(),
            col: self.line.len(),
            node,
            folded,
        });
        self.put(open, Some(4));
        if folded {
            self.put(&format!(" {summary} "), Some(5));
            self.put(close, Some(4));
            // A folded container's insides still count, so the nodes after it keep their numbers.
            self.next += inside;
            return false;
        }
        self.newline();
        true
    }

    fn close(&mut self, close: &str, depth: usize) {
        self.indent(depth);
        self.put(close, Some(4));
    }

    fn comma(&mut self, more: bool) {
        if more {
            self.put(",", Some(4));
        }
        self.newline();
    }
}
