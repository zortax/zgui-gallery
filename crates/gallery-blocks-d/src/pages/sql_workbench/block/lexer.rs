//! SQL split into tokens, for the highlighter and the parser alike.

use std::ops::Range;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tok {
    /// A keyword or an unquoted identifier.
    Word,
    /// A `"quoted identifier"`.
    Quoted,
    /// A `'string literal'`.
    String,
    /// A string literal or a quoted identifier with no closing quote.
    Unterminated,
    Number,
    /// `=`, `<>`, `<=`, `||` and the like.
    Op,
    /// `(`, `)`, `,`, `;`, `.` and `*`.
    Punct,
    /// `-- to the end of the line` or `/* a block */`.
    Comment,
    Space,
    Unknown,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Token {
    pub kind: Tok,
    pub range: Range<usize>,
}

/// The reserved words the highlighter colours and the parser will not take as a name.
pub const KEYWORDS: &[&str] = &[
    "ALL", "ALTER", "ANALYZE", "AND", "AS", "ASC", "BEGIN", "BETWEEN", "BY", "CASE", "COMMIT",
    "CREATE", "DELETE", "DESC", "DISTINCT", "DROP", "ELSE", "END", "EXPLAIN", "FALSE", "FILTER",
    "FROM", "FULL", "GROUP", "HAVING", "ILIKE", "IN", "INNER", "INSERT", "INTO", "IS", "JOIN",
    "LEFT", "LIKE", "LIMIT", "NOT", "NULL", "NULLS", "OFFSET", "ON", "OR", "ORDER", "OUTER",
    "RIGHT", "ROLLBACK", "SELECT", "SET", "SHOW", "TABLE", "THEN", "TRUE", "TRUNCATE", "UNION",
    "UPDATE", "USING", "VALUES", "WHEN", "WHERE", "WITH",
];

pub fn is_keyword(word: &str) -> bool {
    KEYWORDS.iter().any(|k| k.eq_ignore_ascii_case(word))
}

pub fn tokens(text: &str) -> Vec<Token> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        let start = at;
        let c = bytes[at];
        let next = bytes.get(at + 1).copied();
        let kind = if c.is_ascii_whitespace() {
            at = scan(bytes, at, |b| b.is_ascii_whitespace());
            Tok::Space
        } else if c == b'-' && next == Some(b'-') {
            at = scan(bytes, at, |b| b != b'\n');
            Tok::Comment
        } else if c == b'/' && next == Some(b'*') {
            at = text[at + 2..]
                .find("*/")
                .map_or(bytes.len(), |end| at + 2 + end + 2);
            Tok::Comment
        } else if c == b'\'' || c == b'"' {
            at += 1;
            let closed = loop {
                match bytes.get(at) {
                    None => break false,
                    Some(&b) if b == c && bytes.get(at + 1) == Some(&c) => at += 2,
                    Some(&b) if b == c => {
                        at += 1;
                        break true;
                    }
                    Some(_) => at += 1,
                }
            };
            match (c, closed) {
                (_, false) => Tok::Unterminated,
                (b'\'', true) => Tok::String,
                _ => Tok::Quoted,
            }
        } else if c.is_ascii_digit() || (c == b'.' && next.is_some_and(|b| b.is_ascii_digit())) {
            at = scan(bytes, at, |b| b.is_ascii_digit() || b == b'.');
            Tok::Number
        } else if c.is_ascii_alphabetic() || c == b'_' || c >= 0x80 {
            at = scan(bytes, at, |b| {
                b.is_ascii_alphanumeric() || b == b'_' || b >= 0x80
            });
            Tok::Word
        } else if b"(),;.*".contains(&c) {
            at += 1;
            Tok::Punct
        } else if b"=<>!|+-/%:~".contains(&c) {
            at = scan(bytes, at, |b| b"=<>!|:~".contains(&b)).max(at + 1);
            Tok::Op
        } else {
            at += text[at..].chars().next().map_or(1, char::len_utf8);
            Tok::Unknown
        };
        out.push(Token {
            kind,
            range: start..at,
        });
    }
    out
}

fn scan(bytes: &[u8], from: usize, keep: impl Fn(u8) -> bool) -> usize {
    let mut at = from + 1;
    while at < bytes.len() && keep(bytes[at]) {
        at += 1;
    }
    at
}

/// The statement the caret is in: from the `;` before it to the `;` after it, trimmed. A caret
/// in the blank lines after a statement belongs to that statement, as in every SQL console.
pub fn statement_at(text: &str, caret: usize) -> Option<Range<usize>> {
    let mut starts = vec![0];
    for token in tokens(text) {
        if token.kind == Tok::Punct && &text[token.range.clone()] == ";" {
            starts.push(token.range.end);
        }
    }
    let spans: Vec<Range<usize>> = starts
        .iter()
        .enumerate()
        .map(|(i, &s)| s..starts.get(i + 1).map_or(text.len(), |&e| e))
        .filter_map(|span| trimmed(text, span))
        .collect();
    spans
        .iter()
        .rev()
        .find(|span| span.start <= caret)
        .or_else(|| spans.first())
        .cloned()
}

/// The range without surrounding blanks, comments or its closing `;`, if anything is left.
pub fn trimmed(text: &str, span: Range<usize>) -> Option<Range<usize>> {
    let inner = tokens(&text[span.clone()]);
    let meaningful = |t: &&Token| {
        !matches!(t.kind, Tok::Space | Tok::Comment) && &text[span.start..][t.range.clone()] != ";"
    };
    let first = inner.iter().find(meaningful)?;
    let last = inner.iter().rev().find(meaningful)?;
    Some(span.start + first.range.start..span.start + last.range.end)
}
