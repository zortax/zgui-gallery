use zgui::prelude::*;

use super::console::Console;

/// Whether `hay` contains `needle`, ignoring ASCII case. `needle` is already lower case.
pub fn contains_ci(hay: &str, needle: &str) -> bool {
    find_ci(hay.as_bytes(), needle.as_bytes(), 0).is_some()
}

/// Where `needle` (lower case) next occurs in `hay` at or after `from`, ignoring ASCII case.
/// Most positions fail on their first byte, so that byte is compared before the rest.
fn find_ci(hay: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    let (&first, rest) = needle.split_first()?;
    let last = hay.len().checked_sub(needle.len())?;
    (from..=last).find(|&at| {
        hay[at].to_ascii_lowercase() == first
            && hay[at + 1..at + needle.len()].eq_ignore_ascii_case(rest)
    })
}

/// `text` cut into runs that alternate between not matching and matching `needle`.
///
/// Matches are found byte by byte, but a match of a valid UTF-8 needle starts and ends on
/// character boundaries, so every run is a valid slice.
pub fn runs(text: &str, needle: &str) -> Vec<(String, bool)> {
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(start) = find_ci(text.as_bytes(), needle.as_bytes(), at) {
        if start > at {
            out.push((text[at..start].to_owned(), false));
        }
        let end = start + needle.len();
        out.push((text[start..end].to_owned(), true));
        at = end;
    }
    if at < text.len() || out.is_empty() {
        out.push((text[at..].to_owned(), false));
    }
    out
}

impl Console {
    /// Takes a new query and finds its matches among the lines the list shows. A query that
    /// extends the last one, as typing does, can only match lines the last one matched, so only
    /// those are searched again.
    pub fn set_query(self, query: String) {
        if self.query.with_untracked(|q| *q == query) {
            return;
        }
        let needle = query.to_ascii_lowercase();
        let narrows = self
            .query
            .with_untracked(|q| !q.is_empty() && needle.starts_with(&q.to_ascii_lowercase()));
        self.query.set(query);
        let previous = narrows.then(|| self.matches.get_untracked());
        let matches = if needle.is_empty() {
            Vec::new()
        } else {
            self.visible.with_untracked(|visible| {
                self.lines.with_value(|lines| {
                    let hit = |at: &u32| {
                        contains_ci(&lines[visible[*at as usize] as usize].message, &needle)
                    };
                    match previous {
                        Some(mut previous) => {
                            previous.retain(hit);
                            previous
                        }
                        None => (0..visible.len() as u32).filter(hit).collect(),
                    }
                })
            })
        };
        self.matches.set(matches);
        self.found.set(None);
    }

    /// Moves to the next match after the selected line (or the top of the view), or the one
    /// before it, wrapping round, and selects its line.
    pub fn find(self, forward: bool) {
        let count = self.matches.with_untracked(Vec::len);
        if count == 0 {
            self.found.set(None);
            return;
        }
        let index = match self.found.get_untracked() {
            Some(i) if forward => (i + 1) % count,
            Some(i) => (i + count - 1) % count,
            None => {
                let from = self
                    .selected
                    .get_untracked()
                    .and_then(|id| self.position_of(id))
                    .map_or(self.top_row() as i64 - 1, |at| at as i64);
                self.matches.with_untracked(|m| {
                    if forward {
                        m.iter().position(|p| i64::from(*p) > from).unwrap_or(0)
                    } else {
                        m.iter()
                            .rposition(|p| i64::from(*p) < from)
                            .unwrap_or(count - 1)
                    }
                })
            }
        };
        let at = self.matches.with_untracked(|m| m[index]) as usize;
        let id = self.visible.with_untracked(|v| v[at]);
        self.found.set(Some(index));
        self.selected.set(Some(id));
        self.reveal(at, true);
    }
}
