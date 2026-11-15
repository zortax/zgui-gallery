//! Markdown inside a line: emphasis, code, highlights, links, wiki links and tags.

/// One run of a line, as the preview draws it.
#[derive(Clone, PartialEq, Debug)]
pub enum Inline {
    Text(String),
    Strong(String),
    Emphasis(String),
    Code(String),
    /// `==highlighted==`.
    Mark(String),
    /// `[[Target]]`, `[[Target#Heading]]` or `[[Target|label]]`.
    Wiki {
        target: String,
        label: String,
    },
    /// `[label](url)`.
    Link {
        label: String,
        url: String,
    },
    /// `#tag`, without the hash.
    Tag(String),
}

/// Splits a line (or a paragraph joined from lines) into runs. Anything that does not close is
/// plain text, as it is in every Markdown renderer.
pub fn parse(text: &str) -> Vec<Inline> {
    let mut runs = Vec::new();
    let mut plain = String::new();
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        match token(rest, plain.chars().last()) {
            Some((run, len)) => {
                if !plain.is_empty() {
                    runs.push(Inline::Text(core::mem::take(&mut plain)));
                }
                runs.push(run);
                rest = &rest[len..];
            }
            None => {
                plain.push(c);
                rest = &rest[c.len_utf8()..];
            }
        }
    }
    if !plain.is_empty() {
        runs.push(Inline::Text(plain));
    }
    runs
}

/// The run that starts at the beginning of `s`, and how many bytes it takes.
fn token(s: &str, before: Option<char>) -> Option<(Inline, usize)> {
    if let Some(inner) = s.strip_prefix("[[") {
        let end = inner.find("]]")?;
        let (target, label) = wiki_parts(&inner[..end]);
        return Some((Inline::Wiki { target, label }, end + 4));
    }
    let word_before = before.is_some_and(char::is_alphanumeric);
    let (open, make): (&str, fn(String) -> Inline) = match s.as_bytes() {
        [b'`', ..] => ("`", Inline::Code),
        [b'*', b'*', ..] => ("**", Inline::Strong),
        [b'=', b'=', ..] => ("==", Inline::Mark),
        [b'*' | b'_', ..] if !word_before => (&s[..1], Inline::Emphasis),
        [b'[', ..] => return link(s),
        [b'#', ..] if before.is_none_or(char::is_whitespace) => {
            let len = tag_len(&s[1..]);
            return (len > 0).then(|| (Inline::Tag(s[1..=len].to_owned()), len + 1));
        }
        _ => return None,
    };
    let inner = &s[open.len()..];
    let end = inner.find(open).filter(|&end| end > 0)?;
    Some((make(inner[..end].to_owned()), end + 2 * open.len()))
}

/// `[label](url)`.
fn link(s: &str) -> Option<(Inline, usize)> {
    let close = s.find("](")?;
    let end = s[close + 2..].find(')')? + close + 2;
    let label = s[1..close].to_owned();
    let url = s[close + 2..end].to_owned();
    Some((Inline::Link { label, url }, end + 1))
}

/// The note a wiki link points at and what it reads as: the label after a `|`, or the link as
/// written.
pub fn wiki_parts(body: &str) -> (String, String) {
    let (link, label) = match body.split_once('|') {
        Some((link, label)) => (link, Some(label)),
        None => (body, None),
    };
    let target = link.split('#').next().unwrap_or(link).trim().to_owned();
    let label = label.unwrap_or(link).trim().to_owned();
    (target, label)
}

/// How long the tag at the start of `s` (after its hash) is: letters, digits, `-`, `_` and `/`,
/// with at least one that is not a digit, so `#1` is not a tag.
pub fn tag_len(s: &str) -> usize {
    let len = s
        .char_indices()
        .find(|&(_, c)| !(c.is_alphanumeric() || matches!(c, '-' | '_' | '/')))
        .map_or(s.len(), |(at, _)| at);
    if s[..len].chars().all(|c| c.is_ascii_digit()) {
        0
    } else {
        len
    }
}

#[cfg(test)]
mod tests {
    use super::{Inline, parse};

    #[test]
    fn links_tags_and_emphasis_split_out() {
        let runs = parse("See [[Glue-ups|glue]] and **all** #safety now");
        assert_eq!(
            runs,
            vec![
                Inline::Text("See ".into()),
                Inline::Wiki {
                    target: "Glue-ups".into(),
                    label: "glue".into()
                },
                Inline::Text(" and ".into()),
                Inline::Strong("all".into()),
                Inline::Text(" ".into()),
                Inline::Tag("safety".into()),
                Inline::Text(" now".into()),
            ]
        );
    }

    #[test]
    fn unclosed_marks_are_text() {
        assert_eq!(parse("a * b"), vec![Inline::Text("a * b".into())]);
        assert_eq!(parse("issue #1"), vec![Inline::Text("issue #1".into())]);
    }
}
