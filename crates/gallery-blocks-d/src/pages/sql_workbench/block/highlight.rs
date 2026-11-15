//! SQL colouring. zgui-editor's bundled grammars have no SQL, so the console colours its own
//! text: the lexer's tokens become spans over a small capture vocabulary, handed to the editor
//! with `set_highlights`. Each capture reads `--syntax-<name>` from the theme, like a grammar's.

use zgui_editor::EditorHandle;
use zgui_editor::syntax::LineSpan;

use super::catalog::{FUNCTIONS, RELATIONS, SCHEMAS};
use super::lexer::{Tok, is_keyword, tokens};

/// The capture names, in the order a span's index counts into.
const CAPTURES: [&str; 9] = [
    "keyword",
    "string",
    "number",
    "comment",
    "operator",
    "punctuation",
    "function",
    "type",
    "module",
];

const FUNCTION_NAMES: &[&str] = &[
    "count",
    "sum",
    "avg",
    "min",
    "max",
    "round",
    "now",
    "lower",
    "upper",
    "coalesce",
    "date_trunc",
    "version",
    "current_database",
];

const TYPE_NAMES: &[&str] = &[
    "bigint",
    "integer",
    "int",
    "text",
    "numeric",
    "boolean",
    "date",
    "timestamptz",
    "uuid",
    "varchar",
    "interval",
];

/// Which capture a token takes, if any.
fn capture(kind: Tok, word: &str, next: Option<&str>) -> Option<u16> {
    let lower = word.to_ascii_lowercase();
    let known = |list: &[&str]| list.contains(&lower.as_str());
    match kind {
        Tok::String | Tok::Unterminated => Some(1),
        Tok::Number => Some(2),
        Tok::Comment => Some(3),
        Tok::Op => Some(4),
        Tok::Punct => Some(5),
        Tok::Word
            if next == Some("(")
                && (known(FUNCTION_NAMES) || FUNCTIONS.iter().any(|f| f.name == lower)) =>
        {
            Some(6)
        }
        Tok::Word if is_keyword(word) => Some(0),
        Tok::Word if known(TYPE_NAMES) || RELATIONS.iter().any(|r| r.name == lower) => Some(7),
        Tok::Word if SCHEMAS.contains(&lower.as_str()) => Some(8),
        _ => None,
    }
}

/// Spans for every line of `text`, in line-local bytes. A comment or string over several lines
/// is cut at each line break.
pub fn spans(text: &str) -> Vec<Vec<LineSpan>> {
    let starts: Vec<usize> = std::iter::once(0)
        .chain(text.match_indices('\n').map(|(i, _)| i + 1))
        .collect();
    let mut lines = vec![Vec::new(); starts.len()];
    let toks = tokens(text);
    let meaningful: Vec<usize> = (0..toks.len())
        .filter(|&i| toks[i].kind != Tok::Space)
        .collect();
    for (n, &i) in meaningful.iter().enumerate() {
        let token = &toks[i];
        let next = meaningful.get(n + 1).map(|&j| &text[toks[j].range.clone()]);
        let Some(cap) = capture(token.kind, &text[token.range.clone()], next) else {
            continue;
        };
        let first = starts.partition_point(|&s| s <= token.range.start) - 1;
        let mut line = first;
        while line < starts.len() && starts[line] < token.range.end {
            let line_end = starts.get(line + 1).map_or(text.len(), |&s| s - 1);
            let from = token.range.start.max(starts[line]);
            let to = token.range.end.min(line_end);
            if to > from {
                lines[line].push((
                    (from - starts[line]) as u32,
                    (to - starts[line]) as u32,
                    cap,
                ));
            }
            line += 1;
        }
    }
    lines
}

/// Colours the whole of the editor's text. The first call names the vocabulary; later calls
/// replace every line's spans, including lines that no longer have any.
pub fn paint(editor: &EditorHandle, first: bool) {
    let text = editor.query(|s| s.rope().to_string());
    let lines = spans(&text).into_iter().map(Into::into).collect();
    if first {
        editor.set_highlights(CAPTURES.iter().map(|c| (*c).to_owned()).collect(), lines);
    } else {
        editor.put_highlights(0, lines);
    }
}
