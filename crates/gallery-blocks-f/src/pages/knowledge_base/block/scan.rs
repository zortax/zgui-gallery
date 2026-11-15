//! What the vault reads out of a note's text without rendering it: front matter, wiki links with
//! their byte ranges, tags, headings and the word count.

use core::ops::Range;

use super::inline::{tag_len, wiki_parts};

/// One line of a text: its number, the byte it starts at, and its text without the line break.
pub fn lines(text: &str) -> impl Iterator<Item = (usize, usize, &str)> {
    let mut at = 0;
    text.split_inclusive('\n').enumerate().map(move |(n, raw)| {
        let start = at;
        at += raw.len();
        (n, start, raw.trim_end_matches(['\n', '\r']))
    })
}

/// The front matter between the two `---` lines at the top: its `key: value` pairs, and the
/// line the body starts on.
pub fn front_matter(text: &str) -> (Vec<(String, String)>, usize) {
    let mut found = lines(text);
    if found.next().map(|(_, _, line)| line) != Some("---") {
        return (Vec::new(), 0);
    }
    let mut props = Vec::new();
    for (n, _, line) in found {
        if line == "---" {
            return (props, n + 1);
        }
        if let Some((key, value)) = line.split_once(':') {
            props.push((key.trim().to_owned(), value.trim().to_owned()));
        }
    }
    // Never closed: it is not front matter but an ordinary rule.
    (Vec::new(), 0)
}

/// The items of a front-matter list, written `[a, b]` or `a, b`.
pub fn list_value(value: &str) -> Vec<String> {
    value
        .trim_start_matches('[')
        .trim_end_matches(']')
        .split(',')
        .map(|item| item.trim().trim_matches('"').to_owned())
        .filter(|item| !item.is_empty())
        .collect()
}

/// Whether each line is inside a fenced code block, where nothing is a link, tag or heading.
fn code_lines(text: &str) -> Vec<bool> {
    let mut fenced = false;
    lines(text)
        .map(|(_, _, line)| {
            if line.trim_start().starts_with("```") {
                fenced = !fenced;
                return true;
            }
            fenced
        })
        .collect()
}

/// A wiki link as written: the whole `[[…]]`, the target's bytes inside it, and the note it
/// names.
#[derive(Clone, PartialEq, Debug)]
pub struct WikiRef {
    pub range: Range<usize>,
    pub target_range: Range<usize>,
    pub target: String,
    pub line: usize,
}

/// Every wiki link of a text, in order, front matter included (a property can link a note).
pub fn wiki_refs(text: &str) -> Vec<WikiRef> {
    let code = code_lines(text);
    let mut refs = Vec::new();
    for (n, start, line) in lines(text) {
        if code[n] {
            continue;
        }
        let mut from = 0;
        while let Some(open) = line[from..].find("[[").map(|at| at + from) {
            let Some(close) = line[open + 2..].find("]]").map(|at| at + open + 2) else {
                break;
            };
            let body = &line[open + 2..close];
            let (target, _) = wiki_parts(body);
            let target_len = body.find(['#', '|']).unwrap_or(body.len());
            let target_at = start + open + 2;
            refs.push(WikiRef {
                range: start + open..start + close + 2,
                target_range: target_at..target_at + target_len,
                target,
                line: n,
            });
            from = close + 2;
        }
    }
    refs
}

/// The tags of a note: those its front matter lists, then those written in its text, each once.
pub fn tags(text: &str) -> Vec<String> {
    let (props, body) = front_matter(text);
    let mut tags: Vec<String> = props
        .iter()
        .filter(|(key, _)| key == "tags")
        .flat_map(|(_, value)| list_value(value))
        .collect();
    let code = code_lines(text);
    for (n, _, line) in lines(text).skip(body) {
        if code[n] {
            continue;
        }
        let mut before = ' ';
        for (at, c) in line.char_indices() {
            if c == '#' && before.is_whitespace() {
                let len = tag_len(&line[at + 1..]);
                let tag = &line[at + 1..at + 1 + len];
                if len > 0 && !tags.iter().any(|t| t == tag) {
                    tags.push(tag.to_owned());
                }
            }
            before = c;
        }
    }
    tags
}

/// The level and the title of a heading line, `## Title`.
pub fn heading(line: &str) -> Option<(u8, &str)> {
    let level = line.bytes().take_while(|&b| b == b'#').count();
    let title = line[level..].strip_prefix(' ')?;
    (1..=6)
        .contains(&level)
        .then_some((level as u8, title.trim()))
}

/// The words and the characters of a note's body, without its front matter or line breaks.
pub fn counts(text: &str) -> (usize, usize) {
    let (_, body) = front_matter(text);
    let mut words = 0;
    let mut chars = 0;
    for (_, _, line) in lines(text).skip(body) {
        chars += line.chars().count();
        words += line
            .split_whitespace()
            .filter(|word| word.chars().any(char::is_alphanumeric))
            .count();
    }
    (words, chars)
}

#[cfg(test)]
mod tests {
    use super::{counts, front_matter, heading, tags, wiki_refs};

    const NOTE: &str = "---\ntags: [a, b]\n---\n# Title\nSee [[Glue-ups#Open time|glue]].\n```\n#not [[Code]]\n```\nMore #c and #a.\n";

    #[test]
    fn front_matter_ends_at_its_rule() {
        let (props, body) = front_matter(NOTE);
        assert_eq!(props, vec![("tags".to_owned(), "[a, b]".to_owned())]);
        assert_eq!(body, 3);
    }

    #[test]
    fn links_skip_code_and_keep_their_target_bytes() {
        let refs = wiki_refs(NOTE);
        assert_eq!(refs.len(), 1);
        assert_eq!(refs[0].target, "Glue-ups");
        assert_eq!(&NOTE[refs[0].target_range.clone()], "Glue-ups");
        assert_eq!(&NOTE[refs[0].range.clone()], "[[Glue-ups#Open time|glue]]");
    }

    #[test]
    fn tags_come_from_both_places_once() {
        assert_eq!(tags(NOTE), vec!["a", "b", "c"]);
    }

    #[test]
    fn headings_and_counts_are_read() {
        assert_eq!(heading("## Open time"), Some((2, "Open time")));
        assert_eq!(counts("---\nx: y\n---\nTwo words\n- [ ] three\n"), (3, 20));
    }
}
