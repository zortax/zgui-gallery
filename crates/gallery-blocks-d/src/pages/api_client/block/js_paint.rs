//! Colouring the `fetch` sample. zgui-editor bundles no JavaScript grammar, so a small lexer
//! finds the tokens and hands them to `set_highlights` as spans over `--syntax-*` captures.

use zgui_editor::EditorHandle;
use zgui_editor::syntax::LineSpan;

const CAPTURES: [&str; 7] = [
    "keyword",
    "string",
    "number",
    "function",
    "property",
    "punctuation",
    "constant.builtin",
];

const KEYWORDS: [&str; 10] = [
    "const", "let", "await", "async", "if", "throw", "new", "return", "function", "of",
];

/// The spans of one line of JavaScript.
pub fn line_spans(line: &str) -> Vec<LineSpan> {
    let bytes = line.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    let span = |from: usize, to: usize, cap: u16| (from as u32, to as u32, cap);
    while i < bytes.len() {
        let c = bytes[i];
        let start = i;
        match c {
            b'"' | b'\'' | b'`' => {
                i += 1;
                while i < bytes.len() && bytes[i] != c {
                    i += if bytes[i] == b'\\' { 2 } else { 1 };
                }
                i = (i + 1).min(bytes.len());
                out.push(span(start, i, 1));
            }
            b'0'..=b'9' => {
                while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b'.') {
                    i += 1;
                }
                out.push(span(start, i, 2));
            }
            c if c.is_ascii_alphabetic() || c == b'_' || c == b'$' => {
                while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                    i += 1;
                }
                let word = &line[start..i];
                let next = line[i..].trim_start().chars().next();
                let after_dot = start > 0 && bytes[start - 1] == b'.';
                let cap = if KEYWORDS.contains(&word) {
                    Some(0)
                } else if matches!(word, "true" | "false" | "null" | "JSON") {
                    Some(6)
                } else if next == Some('(') {
                    Some(3)
                } else if after_dot || next == Some(':') {
                    Some(4)
                } else {
                    None
                };
                if let Some(cap) = cap {
                    out.push(span(start, i, cap));
                }
            }
            b'{' | b'}' | b'(' | b')' | b'[' | b']' | b',' | b';' | b':' | b'.' => {
                i += 1;
                out.push(span(start, i, 5));
            }
            _ => i += line[i..].chars().next().map_or(1, char::len_utf8),
        }
    }
    out
}

/// Colours the whole of the editor's text.
pub fn paint_js(editor: &EditorHandle) {
    let text = editor.query(|s| s.rope().to_string());
    let lines = text.split('\n').map(|l| line_spans(l).into()).collect();
    editor.set_highlights(CAPTURES.iter().map(|c| (*c).to_owned()).collect(), lines);
}
