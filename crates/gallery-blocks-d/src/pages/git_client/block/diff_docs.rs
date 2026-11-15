use std::ops::Range;
use std::rc::Rc;

use zgui_editor::{Decoration, Document, GutterLabel, GutterMark, GutterSource};

use super::diff::{FileDiff, LineKind};

/// What one line of a diff document is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum RowKind {
    Context,
    Added,
    Removed,
    /// An empty line on one side of a split diff, across from a line only the other side has.
    Filler,
}

/// One document of a diff, and everything its editors draw over it: a band per changed line, a
/// tint over the changed words, a `+` or `−` beside the number, and the numbers themselves.
#[derive(Default)]
pub struct Pane {
    text: String,
    labels: Vec<String>,
    kinds: Vec<RowKind>,
    starts: Vec<usize>,
    words: Vec<(Range<usize>, bool)>,
}

impl Pane {
    fn push(&mut self, kind: RowKind, text: &str, label: String) {
        self.starts.push(self.text.len());
        self.text.push_str(text);
        self.text.push('\n');
        self.labels.push(label);
        self.kinds.push(kind);
    }

    /// Marks the bytes `from..to` of the last line pushed as changed words.
    fn word(&mut self, chars: Range<usize>, added: bool) {
        let start = self.starts[self.starts.len() - 1];
        let line = &self.text[start..self.text.len() - 1];
        let byte = |c: usize| line.char_indices().nth(c).map_or(line.len(), |(b, _)| b);
        let range = start + byte(chars.start)..start + byte(chars.end);
        if !range.is_empty() {
            self.words.push((range, added));
        }
    }

    pub fn document(&self) -> Document {
        Document::new(&self.text)
    }

    /// Full-width bands for changed lines, one per run of equal lines; each range takes the
    /// line's newline too, so an empty added line is still tinted.
    pub fn decorations(&self) -> Vec<Decoration> {
        let mut out = Vec::new();
        let mut line = 0;
        while line < self.kinds.len() {
            let kind = self.kinds[line];
            let mut end = line + 1;
            while end < self.kinds.len() && self.kinds[end] == kind {
                end += 1;
            }
            let paint = match kind {
                RowKind::Added => Some("gitc-added-line"),
                RowKind::Removed => Some("gitc-removed-line"),
                RowKind::Filler => Some("gitc-filler-line"),
                RowKind::Context => None,
            };
            let to = self.starts.get(end).copied().unwrap_or(self.text.len());
            if let Some(paint) = paint {
                out.push(Decoration::line_background(self.starts[line]..to, paint));
            }
            line = end;
        }
        for (range, added) in &self.words {
            let paint = if *added {
                "gitc-added-word"
            } else {
                "gitc-removed-word"
            };
            out.push(Decoration::background(range.clone(), paint));
        }
        out
    }

    pub fn marks(&self) -> Vec<GutterMark> {
        (0..self.kinds.len())
            .filter_map(|line| match self.kinds[line] {
                RowKind::Added => Some(GutterMark::new(line, "+", "gitc-added-mark")),
                RowKind::Removed => Some(GutterMark::new(line, "−", "gitc-removed-mark")),
                _ => None,
            })
            .collect()
    }

    /// The line numbers, which a diff takes from the file rather than from the document.
    pub fn gutter(&self) -> GutterSource {
        let labels = self.labels.clone();
        GutterSource {
            paints: Vec::new(),
            label: Rc::new(move |line| {
                labels
                    .get(line)
                    .filter(|l| !l.trim().is_empty())
                    .map(|l| GutterLabel {
                        text: l.as_str().into(),
                        paint: None,
                    })
            }),
        }
    }
}

/// A file's diff as editor documents: one unified, and the two sides of a split view with
/// filler lines so that the rows line up. Each hunk is a window of lines into them.
pub struct DiffDocs {
    pub unified: Pane,
    pub left: Pane,
    pub right: Pane,
    /// Each hunk's lines in the unified document, and in both split documents.
    pub hunks: Vec<(Range<usize>, Range<usize>)>,
    /// How many cells one column of line numbers takes: the largest number's digits and a space.
    pub cells: u16,
}

fn number(n: Option<u32>) -> String {
    n.map(|n| n.to_string()).unwrap_or_default()
}

/// How far two lines agree at the start and at the end, in characters, when they are similar
/// enough for the difference to be worth pointing at.
fn changed_middle(old: &str, new: &str) -> Option<(Range<usize>, Range<usize>)> {
    let (a, b): (Vec<char>, Vec<char>) = (old.chars().collect(), new.chars().collect());
    let prefix = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let room = a.len().min(b.len()) - prefix;
    let suffix = a
        .iter()
        .rev()
        .zip(b.iter().rev())
        .take(room)
        .take_while(|(x, y)| x == y)
        .count();
    let same = prefix + suffix;
    (same * 3 >= a.len().max(b.len())).then(|| (prefix..a.len() - suffix, prefix..b.len() - suffix))
}

pub fn build(file: &FileDiff) -> DiffDocs {
    let last = file
        .hunks
        .iter()
        .flat_map(|h| &h.lines)
        .flat_map(|l| [l.old, l.new])
        .flatten()
        .max()
        .unwrap_or(0);
    let w = last.to_string().len().max(2) + 1;
    let mut docs = DiffDocs {
        unified: Pane::default(),
        left: Pane::default(),
        right: Pane::default(),
        hunks: Vec::new(),
        cells: w as u16,
    };
    for hunk in &file.hunks {
        let (u0, s0) = (docs.unified.kinds.len(), docs.left.kinds.len());
        let lines = &hunk.lines;
        let mut i = 0;
        while i < lines.len() {
            if lines[i].kind == LineKind::Context {
                let line = &lines[i];
                let label = format!("{:>w$}{:>w$}", number(line.old), number(line.new));
                docs.unified.push(RowKind::Context, &line.text, label);
                docs.left
                    .push(RowKind::Context, &line.text, number(line.old));
                docs.right
                    .push(RowKind::Context, &line.text, number(line.new));
                i += 1;
                continue;
            }
            // A change: the removed lines, then the added ones, paired row by row.
            let removed: Vec<_> = lines[i..]
                .iter()
                .take_while(|l| l.kind == LineKind::Removed)
                .collect();
            let added: Vec<_> = lines[i + removed.len()..]
                .iter()
                .take_while(|l| l.kind == LineKind::Added)
                .collect();
            let pairs: Vec<_> = (0..removed.len().min(added.len()))
                .map(|n| changed_middle(&removed[n].text, &added[n].text))
                .collect();
            for (n, line) in removed.iter().enumerate() {
                docs.unified.push(
                    RowKind::Removed,
                    &line.text,
                    format!("{:>w$}{:w$}", number(line.old), ""),
                );
                if let Some(Some((old, _))) = pairs.get(n) {
                    docs.unified.word(old.clone(), false);
                }
            }
            for (n, line) in added.iter().enumerate() {
                docs.unified.push(
                    RowKind::Added,
                    &line.text,
                    format!("{:w$}{:>w$}", "", number(line.new)),
                );
                if let Some(Some((_, new))) = pairs.get(n) {
                    docs.unified.word(new.clone(), true);
                }
            }
            for n in 0..removed.len().max(added.len()) {
                match removed.get(n) {
                    Some(line) => docs
                        .left
                        .push(RowKind::Removed, &line.text, number(line.old)),
                    None => docs.left.push(RowKind::Filler, "", String::new()),
                }
                match added.get(n) {
                    Some(line) => docs
                        .right
                        .push(RowKind::Added, &line.text, number(line.new)),
                    None => docs.right.push(RowKind::Filler, "", String::new()),
                }
                if let Some(Some((old, new))) = pairs.get(n) {
                    docs.left.word(old.clone(), false);
                    docs.right.word(new.clone(), true);
                }
            }
            i += removed.len() + added.len();
            if removed.is_empty() && added.is_empty() {
                i += 1;
            }
        }
        docs.hunks
            .push((u0..docs.unified.kinds.len(), s0..docs.left.kinds.len()));
    }
    docs
}
