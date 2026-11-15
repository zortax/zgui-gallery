//! A small Markdown reader for the preview: the blocks of a note, each with the line it starts on
//! and a key that stays the same while its text does.

use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};

use super::scan::{front_matter, heading, lines};

/// One block of a note.
#[derive(Clone, PartialEq, Debug)]
pub enum Block {
    Heading {
        level: u8,
        text: String,
    },
    Paragraph(String),
    List(Vec<Item>),
    /// A quote, or an Obsidian callout (`> [!tip] Title`); one string per paragraph.
    Quote {
        callout: Option<Callout>,
        paragraphs: Vec<String>,
    },
    Code {
        lang: String,
        text: String,
    },
    Table {
        head: Vec<String>,
        rows: Vec<Vec<String>>,
    },
    Rule,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Callout {
    pub kind: String,
    pub title: String,
}

/// One item of a list.
#[derive(Clone, PartialEq, Debug)]
pub struct Item {
    pub depth: usize,
    /// `None` for a bullet, the number for an ordered item.
    pub number: Option<u32>,
    pub task: Option<Task>,
    pub text: String,
}

/// A task item's box: whether it is ticked, and the byte of the character between its brackets,
/// which ticking it replaces.
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct Task {
    pub done: bool,
    pub at: usize,
}

/// A block where it is: the line it starts on, and a key made from its text and how often that
/// text came before. A block keeps its key while the lines above it change.
#[derive(Clone, PartialEq, Debug)]
pub struct Placed {
    pub key: u64,
    pub line: usize,
    pub block: Block,
}

/// A note read for the preview.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Note {
    pub props: Vec<(String, String)>,
    pub blocks: Vec<Placed>,
}

type Line<'a> = (usize, usize, &'a str);

/// Reads a note.
pub fn parse(text: &str) -> Note {
    let (props, body) = front_matter(text);
    let all: Vec<Line<'_>> = lines(text).skip(body).collect();
    let mut blocks = Vec::new();
    let mut seen = HashMap::<u64, u64>::new();
    let mut i = 0;
    while i < all.len() {
        let (n, _, line) = all[i];
        if line.trim().is_empty() {
            i += 1;
            continue;
        }
        let (block, used) = read_block(&all[i..]);
        let mut hasher = DefaultHasher::new();
        for (_, _, line) in &all[i..i + used] {
            line.hash(&mut hasher);
        }
        let hash = hasher.finish();
        let count = seen.entry(hash).or_default();
        let key = hash ^ count.wrapping_mul(0x9E37_79B9_7F4A_7C15);
        *count += 1;
        blocks.push(Placed {
            key,
            line: n,
            block,
        });
        i += used;
    }
    Note { props, blocks }
}

/// The block at the start of `lines`, and how many lines it took.
fn read_block(lines: &[Line<'_>]) -> (Block, usize) {
    let line = lines[0].2;
    if let Some(lang) = line.trim_start().strip_prefix("```") {
        let end = lines[1..]
            .iter()
            .position(|(_, _, l)| l.trim_start().starts_with("```"))
            .map_or(lines.len(), |at| at + 1);
        let text = lines[1..end.min(lines.len())]
            .iter()
            .map(|(_, _, l)| *l)
            .collect::<Vec<_>>()
            .join("\n");
        let block = Block::Code {
            lang: lang.trim().to_owned(),
            text,
        };
        return (block, (end + 1).min(lines.len()));
    }
    if let Some((level, title)) = heading(line) {
        let text = title.to_owned();
        return (Block::Heading { level, text }, 1);
    }
    if matches!(line.trim(), "---" | "***" | "___") {
        return (Block::Rule, 1);
    }
    if line.starts_with('>') {
        return read_quote(lines);
    }
    if is_table_start(lines) {
        return read_table(lines);
    }
    if list_marker(line).is_some() {
        return read_list(lines);
    }
    let used = lines[1..]
        .iter()
        .position(|(_, _, l)| l.trim().is_empty() || starts_block(l))
        .map_or(lines.len(), |at| at + 1);
    (Block::Paragraph(join(&lines[..used])), used)
}

/// Whether a line starts a block of its own, ending a paragraph above it.
fn starts_block(line: &str) -> bool {
    heading(line).is_some()
        || line.starts_with('>')
        || line.trim_start().starts_with("```")
        || line.starts_with('|')
        || list_marker(line).is_some()
}

fn join(lines: &[Line<'_>]) -> String {
    lines
        .iter()
        .map(|(_, _, l)| l.trim())
        .collect::<Vec<_>>()
        .join(" ")
}

fn read_quote(lines: &[Line<'_>]) -> (Block, usize) {
    let used = lines
        .iter()
        .position(|(_, _, l)| !l.starts_with('>'))
        .unwrap_or(lines.len());
    let mut texts: Vec<&str> = lines[..used]
        .iter()
        .map(|(_, _, l)| l[1..].strip_prefix(' ').unwrap_or(&l[1..]))
        .collect();
    let callout = texts.first().and_then(|first| {
        let rest = first.strip_prefix("[!")?;
        let (kind, title) = rest.split_once(']')?;
        let title = match title.trim() {
            "" => capitalised(kind),
            title => title.to_owned(),
        };
        Some(Callout {
            kind: kind.to_ascii_lowercase(),
            title,
        })
    });
    if callout.is_some() {
        texts.remove(0);
    }
    // Blank quoted lines split paragraphs, and so does an attribution line.
    let mut paragraphs = Vec::<String>::new();
    let mut current = String::new();
    for text in texts {
        let text = text.trim();
        if text.is_empty() || text.starts_with('—') {
            if !current.is_empty() {
                paragraphs.push(core::mem::take(&mut current));
            }
            if text.is_empty() {
                continue;
            }
        }
        if !current.is_empty() {
            current.push(' ');
        }
        current.push_str(text);
    }
    if !current.is_empty() {
        paragraphs.push(current);
    }
    (
        Block::Quote {
            callout,
            paragraphs,
        },
        used,
    )
}

fn capitalised(word: &str) -> String {
    let mut chars = word.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(chars).collect()
    })
}

fn is_table_start(lines: &[Line<'_>]) -> bool {
    lines.len() > 1
        && lines[0].2.starts_with('|')
        && lines[1]
            .2
            .chars()
            .all(|c| matches!(c, '|' | '-' | ':' | ' '))
}

fn cells(line: &str) -> Vec<String> {
    line.trim()
        .trim_start_matches('|')
        .trim_end_matches('|')
        .split('|')
        .map(|cell| cell.trim().to_owned())
        .collect()
}

fn read_table(lines: &[Line<'_>]) -> (Block, usize) {
    let used = lines
        .iter()
        .position(|(_, _, l)| !l.starts_with('|'))
        .unwrap_or(lines.len());
    let head = cells(lines[0].2);
    let rows = lines[2..used].iter().map(|(_, _, l)| cells(l)).collect();
    (Block::Table { head, rows }, used)
}

/// A list item's indent, number (none for a bullet) and the byte its text starts at.
fn list_marker(line: &str) -> Option<(usize, Option<u32>, usize)> {
    let indent = line.len() - line.trim_start().len();
    let rest = &line[indent..];
    if let Some(after) = rest
        .strip_prefix("- ")
        .or_else(|| rest.strip_prefix("* "))
        .or_else(|| rest.strip_prefix("+ "))
    {
        return Some((indent, None, line.len() - after.len()));
    }
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    let after = rest[digits..].strip_prefix(". ")?;
    let number = rest[..digits].parse().ok()?;
    Some((indent, Some(number), line.len() - after.len()))
}

fn read_list(lines: &[Line<'_>]) -> (Block, usize) {
    let mut items = Vec::<Item>::new();
    let mut used = 0;
    for &(_, offset, line) in lines {
        if line.trim().is_empty() {
            break;
        }
        match list_marker(line) {
            Some((indent, number, text_at)) => {
                let mut text = &line[text_at..];
                let mut task = None;
                let boxed = text
                    .get(..4)
                    .filter(|b| matches!(*b, "[ ] " | "[x] " | "[X] "));
                if let Some(boxed) = boxed {
                    task = Some(Task {
                        done: boxed != "[ ] ",
                        at: offset + text_at + 1,
                    });
                    text = &text[4..];
                }
                items.push(Item {
                    depth: indent / 2,
                    number,
                    task,
                    text: text.trim().to_owned(),
                });
            }
            // An indented line goes on with the item above it.
            None if line.starts_with(' ') && !items.is_empty() => {
                if let Some(item) = items.last_mut() {
                    item.text.push(' ');
                    item.text.push_str(line.trim());
                }
            }
            None => break,
        }
        used += 1;
    }
    (Block::List(items), used.max(1))
}

#[cfg(test)]
mod tests {
    use super::{Block, parse};

    #[test]
    fn blocks_keep_their_lines_and_keys() {
        let text = "---\ntags: [a]\n---\n# Title\n\nOne\ntwo.\n\n- [ ] task\n  more\n- item\n";
        let note = parse(text);
        assert_eq!(note.blocks.len(), 3);
        assert_eq!(note.blocks[0].line, 3);
        assert_eq!(note.blocks[1].block, Block::Paragraph("One two.".into()));
        let Block::List(items) = &note.blocks[2].block else {
            panic!("a list")
        };
        assert_eq!(items[0].text, "task more");
        let at = items[0].task.unwrap().at;
        assert_eq!(&text[at..=at], " ");
        // An edit above a block leaves its key alone.
        let edited = parse(&text.replace("One", "Uno"));
        assert_eq!(edited.blocks[2].key, note.blocks[2].key);
        assert_ne!(edited.blocks[1].key, note.blocks[1].key);
    }

    #[test]
    fn callouts_tables_and_code_are_read() {
        let note =
            parse("> [!tip]\n> Sharp.\n\n| a | b |\n| - | - |\n| 1 | 2 |\n```text\nx\n```\n");
        let Block::Quote {
            callout,
            paragraphs,
        } = &note.blocks[0].block
        else {
            panic!("a quote")
        };
        assert_eq!(callout.as_ref().unwrap().title, "Tip");
        assert_eq!(paragraphs, &vec!["Sharp.".to_owned()]);
        assert!(matches!(&note.blocks[1].block, Block::Table { rows, .. } if rows.len() == 1));
        assert!(matches!(&note.blocks[2].block, Block::Code { text, .. } if text == "x"));
    }
}
