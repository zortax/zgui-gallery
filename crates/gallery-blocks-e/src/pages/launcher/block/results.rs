use super::data::{ENTRIES, Entry, SUGGESTIONS, Section};
use super::fuzzy::{Match, fuzzy};

/// Row and heading heights, in CSS pixels, as `block.css` sets them. Rows are placed at sums
/// of these, which is what lets them slide.
pub const ROW: f32 = 40.0;
pub const HEAD: f32 = 30.0;

/// How many rows the result list mounts: the suggestions, then every entry once.
pub const ROWS: usize = SUGGESTIONS.len() + ENTRIES.len();

/// Which section a row belongs to and which entry it shows.
pub fn row(index: usize) -> (Section, usize) {
    match SUGGESTIONS.get(index) {
        Some(entry) => (Section::Suggestions, *entry),
        None => {
            let entry = index - SUGGESTIONS.len();
            (ENTRIES[entry].section, entry)
        }
    }
}

/// Where one row sits, and which of its title's characters the search matched.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Placed {
    pub y: f32,
    pub hits: Vec<usize>,
}

/// The root results for one query: where every row and heading goes, or that it is out.
#[derive(Clone, Debug, PartialEq)]
pub struct RootLayout {
    /// By row index.
    pub rows: Vec<Option<Placed>>,
    /// By section, in [`Section::ALL`] order.
    pub heads: [Option<f32>; 5],
    /// The rows shown, top to bottom.
    pub order: Vec<usize>,
    /// Where in `order` each shown section begins.
    pub starts: Vec<usize>,
    pub height: f32,
}

/// Lays the results out for `query`.
///
/// With nothing typed, every section shows in full, suggestions first. Typing hides the
/// suggestions (their entries are in the other sections anyway) and keeps, in each section, the
/// entries whose title or keywords match, best match first and the shorter title of two equal
/// ones. The section with the best match comes first.
pub fn arrange(query: &str) -> RootLayout {
    let query = query.trim();
    let mut layout = RootLayout {
        rows: vec![None; ROWS],
        heads: [None; 5],
        order: Vec::new(),
        starts: Vec::new(),
        height: 0.0,
    };
    let mut sections: Vec<(usize, Vec<(usize, Match)>)> = Section::ALL
        .into_iter()
        .enumerate()
        .filter(|(_, section)| query.is_empty() || *section != Section::Suggestions)
        .map(|(s, section)| {
            let mut found: Vec<(usize, Match)> = (0..ROWS)
                .filter(|r| row(*r).0 == section)
                .filter_map(|r| score(query, &ENTRIES[row(r).1]).map(|m| (r, m)))
                .collect();
            if !query.is_empty() {
                found.sort_by_key(|(r, m)| (-m.score, ENTRIES[row(*r).1].title.len()));
            }
            (s, found)
        })
        .filter(|(_, found)| !found.is_empty())
        .collect();
    sections.sort_by_key(|(_, found)| -found[0].1.score);
    let mut y = 0.0;
    for (s, found) in sections {
        layout.heads[s] = Some(y);
        y += HEAD;
        layout.starts.push(layout.order.len());
        for (r, m) in found {
            layout.rows[r] = Some(Placed { y, hits: m.hits });
            layout.order.push(r);
            y += ROW;
        }
    }
    layout.height = y;
    layout
}

/// How well `entry` answers `query`: by its title, with the characters to highlight, or less
/// well by the start of a keyword, with none. One letter is too little to go by keywords.
fn score(query: &str, entry: &Entry) -> Option<Match> {
    if query.is_empty() {
        return Some(Match::default());
    }
    let query = query.to_lowercase();
    fuzzy(&query, entry.title).or_else(|| {
        (query.chars().count() > 1 && entry.keywords.iter().any(|k| k.starts_with(&query))).then(
            || Match {
                score: 1,
                hits: Vec::new(),
            },
        )
    })
}
