use zgui::geom::{DevicePx, Point};
use zgui::prelude::*;

use super::commit::Commit;
use super::repo::{ROW, Repo, View};

/// What a ref pill in a history row says.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub enum RefLabel {
    /// A local branch; whether it is checked out, and whether its upstream is here too.
    Local {
        name: String,
        head: bool,
        synced: bool,
    },
    Remote(String),
    Tag(String),
}

/// Reading the history, and moving through it.
impl Repo {
    /// A copy of the commit at `index`, newest first.
    pub fn commit_at(self, index: usize) -> Option<Commit> {
        self.commits.with(|c| c.get(index).cloned())
    }

    pub fn index_of(self, hash: &str) -> Option<usize> {
        self.commits
            .with_untracked(|c| c.iter().position(|commit| commit.hash == hash))
    }

    pub fn find(self, hash: &str) -> Option<Commit> {
        self.commits
            .with(|c| c.iter().find(|commit| commit.hash == hash).cloned())
    }

    /// The selected commit, tracked.
    pub fn selected_commit(self) -> Option<Commit> {
        let hash = self.selected.get()?;
        self.find(&hash)
    }

    /// Every ref that points at `hash`: the local branches first, then the remote-tracking
    /// branches no local branch already stands for, then the tags.
    pub fn refs_at(self, hash: &str) -> Vec<RefLabel> {
        let head = self.head.get();
        let remotes = self.remote_refs.get();
        let mut covered: Vec<String> = Vec::new();
        let mut out = Vec::new();
        self.branches.with(|branches| {
            for branch in branches.iter().filter(|b| b.tip == hash) {
                let synced = branch
                    .upstream
                    .as_deref()
                    .is_some_and(|up| remotes.iter().any(|(name, tip)| name == up && tip == hash));
                if synced {
                    covered.extend(branch.upstream.clone());
                }
                out.push(RefLabel::Local {
                    name: branch.name.clone(),
                    head: branch.name == head,
                    synced,
                });
            }
        });
        for (name, tip) in &remotes {
            if tip == hash && !covered.contains(name) {
                out.push(RefLabel::Remote(name.clone()));
            }
        }
        self.tags.with(|tags| {
            for (name, _) in tags.iter().filter(|(_, tip)| tip == hash) {
                out.push(RefLabel::Tag(name.clone()));
            }
        });
        out
    }

    /// Selects a commit and shows its first file.
    pub fn select(self, hash: &str) {
        if self.selected.with_untracked(|s| s.as_deref() != Some(hash)) {
            self.selected.set(Some(hash.to_owned()));
            self.selected_file.set(0);
        }
    }

    /// Shows a commit a sidebar entry points at: the history, scrolled so it is in the middle.
    pub fn show_commit(self, hash: &str) {
        self.view.set(View::History);
        self.select(hash);
        if let Some(at) = self.index_of(hash) {
            self.reveal(at, true);
        }
    }

    /// Records whether the mounted row `node` shows the selected commit.
    pub fn mark_row(self, node: NodeRef, selected: bool) {
        let named = self.current_row.get_untracked() == Some(node);
        if selected && !named {
            self.current_row.set(Some(node));
        } else if !selected && named {
            self.current_row.set(None);
        }
    }

    /// The scroll offset and the scrollport's height, in CSS pixels, from the last frame.
    fn viewport(self) -> (f32, f32) {
        let scale = self.port.scale();
        let position = self.port.scroll_position();
        (
            position.offset.y.0 / scale,
            position.scrollport.height.0 / scale,
        )
    }

    fn scroll_css(self, to: f32, behavior: ScrollBehavior) {
        let to = Point::new(DevicePx(0.0), DevicePx(to.max(0.0) * self.port.scale()));
        self.port.scroll_to(ScrollTarget::Offset(to), behavior);
    }

    /// How many rows fit in the history's scrollport.
    pub fn page_rows(self) -> usize {
        ((self.viewport().1 / ROW).floor() as usize).max(1)
    }

    /// Scrolls so the row at `at` is in view, or centred.
    pub fn reveal(self, at: usize, centre: bool) {
        let (now, port) = self.viewport();
        let top = at as f32 * ROW;
        let to = if centre {
            top - (port - ROW) / 2.0
        } else if top < now {
            top
        } else if top + ROW > now + port {
            top + ROW - port
        } else {
            return;
        };
        self.scroll_css(to, ScrollBehavior::Instant);
    }

    /// Keeps the rows on screen where they are while `count` commits are added at the top. When
    /// the history was at its top, it then glides back up, so the new rows slide in from above
    /// and push the others down rather than appearing in their place.
    pub(super) fn hold_rows(self, count: usize) {
        let (now, _) = self.viewport();
        self.scroll_css(now + count as f32 * ROW, ScrollBehavior::Instant);
        if now <= 0.0 {
            self.scroll_css(0.0, ScrollBehavior::Smooth);
        }
    }

    /// Selects the row at `at`, or the last row, and keeps it in view.
    pub fn select_at(self, at: usize) {
        let len = self.commits.with_untracked(Vec::len);
        if len == 0 {
            return;
        }
        let at = at.min(len - 1);
        let hash = self.commits.with_untracked(|c| c[at].hash.clone());
        self.select(&hash);
        self.reveal(at, false);
    }

    /// Moves the selection by `by` rows.
    pub fn step(self, by: isize) {
        let from = self
            .selected
            .get_untracked()
            .and_then(|hash| self.index_of(&hash))
            .unwrap_or(0);
        self.select_at(from.saturating_add_signed(by));
    }
}
