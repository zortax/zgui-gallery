//! Finding text: every match in the document, which one is current, and bringing it into view.

use std::rc::Rc;

use zgui::prelude::*;
use zgui::reactive::Memo;

use super::annotation::lines_in;
use super::geometry::Rect;
use super::model::{Doc, TextId};
use super::reader::Reader;

/// One match: a run of text and the byte range in it.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct Hit {
    pub text: TextId,
    pub page: usize,
    pub start: usize,
    pub end: usize,
}

/// The search bar's state.
#[derive(Copy, Clone)]
pub struct Search {
    pub open: RwSignal<bool, LocalStorage>,
    pub query: RwSignal<String, LocalStorage>,
    /// Every match, in reading order.
    pub hits: Memo<Vec<Hit>>,
    /// The match that Enter has stepped to, by its index in `hits`.
    pub current: RwSignal<Option<usize>, LocalStorage>,
    pub field: NodeRef,
}

/// Shorter queries than this match nothing, so a first letter does not light up every page.
const SHORTEST: usize = 2;

impl Search {
    pub fn new(doc: StoredValue<Rc<Doc>, LocalStorage>) -> Self {
        let query = RwSignal::new_local(String::new());
        let hits = Memo::new(move |_| query.with(|q| doc.with_value(|doc| find_all(doc, q))));
        Self {
            open: RwSignal::new_local(false),
            query,
            hits,
            current: RwSignal::new_local(None),
            field: NodeRef::new(),
        }
    }

    /// The matches inside one run, as byte ranges and their index among all matches, while the
    /// bar is open.
    pub fn ranges(self, id: TextId) -> Vec<(usize, usize, usize)> {
        if !self.open.get() {
            return Vec::new();
        }
        self.hits.with(|hits| {
            let first = hits.partition_point(|h| h.text < id);
            hits[first..]
                .iter()
                .take_while(|h| h.text == id)
                .enumerate()
                .map(|(i, h)| (h.start, h.end, first + i))
                .collect()
        })
    }
}

/// Every place `query` occurs, ignoring the case of ASCII letters. Matching byte by byte keeps
/// the ranges on character boundaries, because a match of anything else is a match of whole
/// UTF-8 sequences.
fn find_all(doc: &Doc, query: &str) -> Vec<Hit> {
    let needle = query.as_bytes();
    if query.chars().count() < SHORTEST {
        return Vec::new();
    }
    let mut hits = Vec::new();
    for text in &doc.texts {
        let hay = text.text.as_bytes();
        let mut at = 0;
        while at + needle.len() <= hay.len() {
            if hay[at..at + needle.len()].eq_ignore_ascii_case(needle) {
                hits.push(Hit {
                    text: text.id,
                    page: text.page,
                    start: at,
                    end: at + needle.len(),
                });
                at += needle.len();
            } else {
                at += 1;
            }
        }
    }
    hits
}

impl Reader {
    pub fn open_search(self) {
        self.search.open.set(true);
        self.search.field.focus();
        self.search.field.select_all();
    }

    pub fn close_search(self) {
        self.search.open.set(false);
        self.port.focus();
    }

    /// A new query: the first match from the page being read onwards becomes current.
    pub fn set_query(self, query: String) {
        self.search.query.set(query);
        let page = self.page.get_untracked();
        let current = self.search.hits.with_untracked(|hits| {
            (!hits.is_empty()).then(|| hits.iter().position(|h| h.page >= page).unwrap_or(0))
        });
        self.search.current.set(current);
        if let Some(index) = current {
            self.reveal_hit(index);
        }
    }

    /// Steps to the next match, or the one before, wrapping around the document.
    pub fn step_hit(self, forward: bool) {
        let count = self.search.hits.with_untracked(Vec::len);
        if count == 0 {
            return;
        }
        let next = match self.search.current.get_untracked() {
            None => 0,
            Some(i) if forward => (i + 1) % count,
            Some(i) => (i + count - 1) % count,
        };
        self.search.current.set(Some(next));
        self.reveal_hit(next);
    }

    /// Scrolls the current match into view. Where it falls inside its run is worked out from
    /// how far into the run's text it is, a line at a time.
    fn reveal_hit(self, index: usize) {
        let Some(hit) = self
            .search
            .hits
            .with_untracked(|hits| hits.get(index).copied())
        else {
            return;
        };
        let Some(rect) = self.rect(hit.text) else {
            self.go_to_page(hit.page);
            return;
        };
        let text = self.doc.with_value(|doc| doc.text(hit.text));
        let line = text.kind.line();
        let lines = f32::from(lines_in(rect.h, line));
        let before = text.text[..hit.start].chars().count() as f32;
        let row = (before / text.text.chars().count().max(1) as f32 * lines).floor();
        self.show_rect(
            hit.page,
            Rect {
                y: rect.y + row * line,
                h: line,
                ..rect
            },
        );
    }

    /// "3 of 17", "No matches", or nothing before a query is long enough.
    pub fn hit_count(self) -> Option<String> {
        let count = self.search.hits.with(Vec::len);
        if self.search.query.with(|q| q.chars().count() < SHORTEST) {
            return None;
        }
        Some(match (count, self.search.current.get()) {
            (0, _) => "No matches".to_owned(),
            (n, Some(i)) => format!("{} of {n}", i + 1),
            (n, None) => format!("{n} matches"),
        })
    }
}
