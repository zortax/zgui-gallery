use zgui::prelude::*;

use super::console::Console;
use super::data::SOURCES;
use super::line::Line;
use super::scope::{DEFAULT_LEVELS, Range, Scope};
use super::search::contains_ci;

/// What one pass over the lines adds up to.
struct Tally<'a> {
    needle: &'a str,
    sources: Vec<usize>,
    levels: [usize; 6],
    visible: Vec<u32>,
    matches: Vec<u32>,
}

impl Tally<'_> {
    /// Counts one line and reports whether the list shows it.
    fn add(&mut self, id: usize, line: &Line, scope: Scope, mask: u8) -> bool {
        self.sources[usize::from(line.source)] += 1;
        if !scope.admits(line.source) {
            return false;
        }
        self.levels[line.level.index()] += 1;
        if mask & line.level.bit() == 0 {
            return false;
        }
        if !self.needle.is_empty() && contains_ci(&line.message, self.needle) {
            self.matches.push(self.visible.len() as u32);
        }
        self.visible.push(id as u32);
        true
    }
}

impl Console {
    /// Recounts everything from the filters. The only place the visible list is replaced.
    pub fn rebuild(self) {
        let (scope, mask, since) = (
            self.scope.get_untracked(),
            self.levels.get_untracked(),
            self.since.get_untracked(),
        );
        let needle = self.query.with_untracked(|q| q.to_ascii_lowercase());
        let anchor = self.anchor();
        let mut tally = Tally {
            needle: &needle,
            sources: vec![0; SOURCES.len()],
            levels: [0; 6],
            visible: Vec::with_capacity(self.total.get_untracked()),
            matches: Vec::new(),
        };
        self.lines.with_value(|lines| {
            // Lines are in time order, so the range is a suffix.
            let first = lines.partition_point(|line| line.us < since);
            for (id, line) in lines.iter().enumerate().skip(first) {
                tally.add(id, line, scope, mask);
            }
        });
        self.source_counts.set(tally.sources);
        self.level_counts.set(tally.levels);
        self.visible.set(tally.visible);
        self.matches.set(tally.matches);
        self.found.set(None);
        self.unseen.set(0);
        self.settle(anchor);
    }

    /// Appends lines that have just arrived, counting them in without a rebuild. Lines go only
    /// at the end, so every row already on screen keeps its line and nothing moves.
    pub fn ingest(self, arrived: Vec<Line>) {
        if arrived.is_empty() {
            return;
        }
        let (scope, mask, since) = (
            self.scope.get_untracked(),
            self.levels.get_untracked(),
            self.since.get_untracked(),
        );
        let needle = self.query.with_untracked(|q| q.to_ascii_lowercase());
        let base = self.total.get_untracked();
        let mut tally = Tally {
            needle: &needle,
            sources: self.source_counts.get_untracked(),
            levels: self.level_counts.get_untracked(),
            visible: Vec::new(),
            matches: Vec::new(),
        };
        let start = self.visible.with_untracked(Vec::len) as u32;
        for (i, line) in arrived.iter().enumerate() {
            if line.us >= since {
                tally.add(base + i, line, scope, mask);
            }
        }
        let added = tally.visible.len();
        self.lines.update_value(|lines| lines.extend(arrived));
        self.total.set(self.lines.with_value(Vec::len));
        self.source_counts.set(tally.sources);
        self.level_counts.set(tally.levels);
        if added == 0 {
            return;
        }
        self.visible.update(|v| v.extend(tally.visible));
        if !tally.matches.is_empty() {
            self.matches
                .update(|m| m.extend(tally.matches.into_iter().map(|p| p + start)));
        }
        if self.following.get_untracked() {
            self.stick();
        } else {
            self.unseen.update(|n| *n += added);
        }
    }

    pub fn set_scope(self, scope: Scope) {
        if self.scope.get_untracked() != scope {
            self.scope.set(scope);
            self.rebuild();
        }
    }

    pub fn set_levels(self, mask: u8) {
        if self.levels.get_untracked() != mask {
            self.levels.set(mask);
            self.rebuild();
        }
    }

    /// Chooses how far back to reach, measured from now.
    pub fn set_range(self, range: Range) {
        let now = self.clock.get_value();
        self.range.set(range);
        self.since
            .set(range.span().map_or(0, |span| now.saturating_sub(span)));
        self.rebuild();
    }

    /// Whether any filter is away from where the console opened.
    pub fn filtered(self) -> bool {
        self.scope.get() != Scope::All
            || self.levels.get() != DEFAULT_LEVELS
            || self.range.get() != Range::Boot
    }

    pub fn reset_filters(self) {
        self.scope.set(Scope::All);
        self.levels.set(DEFAULT_LEVELS);
        self.range.set(Range::Boot);
        self.since.set(0);
        self.rebuild();
    }
}
