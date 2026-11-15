//! What the vault knows about its notes as a whole: who links to whom, and the tags.

use std::collections::HashMap;

use zgui::prelude::*;

use super::kb::{Kb, Note};
use super::scan::{self, lines};

/// The links and the tags of every note, rebuilt from the texts whenever one changes. A vault of
/// a few dozen notes reads in well under a millisecond, so there is no need to be incremental.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Index {
    /// For each note, the notes it links to, each once, in the order they are first linked.
    pub links: HashMap<u32, Vec<u32>>,
    /// For each note, the titles it links to that no note has.
    pub missing: HashMap<u32, Vec<String>>,
    pub tags: HashMap<u32, Vec<String>>,
}

impl Index {
    pub fn build(notes: &[Note]) -> Self {
        let by_title: HashMap<String, u32> = notes
            .iter()
            .map(|n| (n.title.to_lowercase(), n.id))
            .collect();
        let mut index = Index::default();
        for note in notes {
            let text = note.doc.text();
            let mut links = Vec::new();
            let mut missing = Vec::new();
            for link in scan::wiki_refs(&text) {
                match by_title.get(&link.target.to_lowercase()) {
                    Some(&to) if to != note.id && !links.contains(&to) => links.push(to),
                    Some(_) => {}
                    None if !missing.contains(&link.target) => missing.push(link.target),
                    None => {}
                }
            }
            index.links.insert(note.id, links);
            index.missing.insert(note.id, missing);
            index.tags.insert(note.id, scan::tags(&text));
        }
        index
    }

    /// The notes that link to `id`, in vault order.
    pub fn backlinks(&self, id: u32, order: &[u32]) -> Vec<u32> {
        order
            .iter()
            .copied()
            .filter(|from| self.links.get(from).is_some_and(|to| to.contains(&id)))
            .collect()
    }

    /// Every link between two notes, once per pair, as `(from, to)`.
    pub fn edges(&self) -> Vec<(u32, u32)> {
        let mut edges: Vec<(u32, u32)> = self
            .links
            .iter()
            .flat_map(|(&from, to)| to.iter().map(move |&to| (from.min(to), from.max(to))))
            .collect();
        edges.sort_unstable();
        edges.dedup();
        edges
    }

    /// How many notes a note is linked with, either way.
    pub fn degree(&self, id: u32) -> usize {
        self.edges()
            .iter()
            .filter(|(a, b)| *a == id || *b == id)
            .count()
    }

    /// Every tag with the number of notes that have it, the most used first.
    pub fn tag_counts(&self) -> Vec<(String, usize)> {
        let mut counts = HashMap::<&str, usize>::new();
        for tags in self.tags.values() {
            for tag in tags {
                *counts.entry(tag).or_default() += 1;
            }
        }
        let mut counts: Vec<(String, usize)> = counts
            .into_iter()
            .map(|(tag, n)| (tag.to_owned(), n))
            .collect();
        counts.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        counts
    }
}

/// One line of another note that links to the open one, as the backlinks pane shows it: the text
/// before the link, the link as it reads, and the text after it.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct Mention {
    pub line: usize,
    pub before: String,
    pub link: String,
    pub after: String,
}

impl Kb {
    /// The notes linking to `id`, each with the lines that mention it. Tracked.
    pub fn backlinks(self, id: u32) -> Vec<(u32, Vec<Mention>)> {
        let order: Vec<u32> = self
            .notes
            .with(|notes| notes.iter().map(|n| n.id).collect());
        let from = self.index.with(|index| index.backlinks(id, &order));
        let title = self.title(id);
        from.into_iter()
            .map(|from| (from, mentions(&self.text(from), &title)))
            .collect()
    }

    pub fn backlink_count(self, id: u32) -> usize {
        let order: Vec<u32> = self
            .notes
            .with(|notes| notes.iter().map(|n| n.id).collect());
        self.index.with(|index| index.backlinks(id, &order).len())
    }
}

/// The lines of `text` that link to `title`.
fn mentions(text: &str, title: &str) -> Vec<Mention> {
    let all: Vec<(usize, &str)> = lines(text).map(|(_, at, line)| (at, line)).collect();
    scan::wiki_refs(text)
        .into_iter()
        .filter(|link| link.target.eq_ignore_ascii_case(title))
        .map(|link| {
            let (start, line) = all[link.line];
            let from = link.range.start - start;
            let to = link.range.end - start;
            let (_, label) = super::inline::wiki_parts(&line[from + 2..to - 2]);
            let mut before = tidy(&line[..from]).to_owned();
            // A line that goes on from the one above (an indented continuation, or any line of a
            // paragraph but its first) shows the line above too, for context.
            let marked = ["- ", "* ", "> ", "#"].iter().any(|m| line.starts_with(m))
                || line
                    .split_once(". ")
                    .is_some_and(|(n, _)| n.parse::<u32>().is_ok());
            let above = link.line.checked_sub(1).map(|n| all[n].1.trim());
            let continues = line.starts_with(' ') || !marked;
            if continues
                && let Some(above) =
                    above.filter(|l| !l.is_empty() && !l.starts_with('#') && *l != "---")
            {
                before = format!("{} {before}", tidy(above));
            }
            Mention {
                line: link.line,
                before,
                link: label,
                after: line[to..].trim_end().to_owned(),
            }
        })
        .collect()
}

/// A line's start without its list marker or task box.
fn tidy(text: &str) -> &str {
    let text = text.trim_start();
    let text = text
        .strip_prefix("- ")
        .or_else(|| text.strip_prefix("> "))
        .unwrap_or(text);
    text.strip_prefix("[ ] ")
        .or_else(|| text.strip_prefix("[x] "))
        .unwrap_or(text)
}
