use zgui::prelude::*;

use super::repo::{Change, Entry, Repo};

/// The heights the staging lists are laid out with, in CSS pixels. Rows are placed by
/// `translateY` from these, so a file that moves between the lists slides there.
pub const FILE_ROW: f32 = 26.0;
pub const HEAD_ROW: f32 = 32.0;
pub const LIST_GAP: f32 = 10.0;

#[derive(Clone, PartialEq, Debug)]
pub enum SlotKind {
    /// A list's heading; `true` for the staged list.
    Head(bool),
    /// The line a list shows while it has no files.
    Empty(bool),
    File(Entry),
}

/// One row of the staging lists and where it sits.
#[derive(Clone, PartialEq, Debug)]
pub struct Slot {
    pub key: String,
    pub kind: SlotKind,
    pub y: f32,
}

/// Keeps a change's bare-path key on the row that still exists, so a file leaving one list
/// takes its row with it to the other.
fn settle(change: &mut Change) {
    if !change.has(false) {
        change.primary_staged = true;
    } else if !change.has(true) {
        change.primary_staged = false;
    }
}

/// Staging and unstaging.
impl Repo {
    /// The files in one list, tracked.
    pub fn entries(self, staged: bool) -> Vec<Entry> {
        self.changes.with(|changes| {
            changes
                .iter()
                .filter(|c| c.has(staged))
                .map(|c| Entry {
                    path: c.file.path.clone(),
                    staged,
                })
                .collect()
        })
    }

    pub fn count(self, staged: bool) -> usize {
        self.changes
            .with(|changes| changes.iter().filter(|c| c.has(staged)).count())
    }

    /// The change to `path`, tracked.
    pub fn change(self, path: &str) -> Option<Change> {
        self.changes
            .with(|changes| changes.iter().find(|c| c.file.path == path).cloned())
    }

    /// Both lists as one column of rows: each heading, then its files or its empty line.
    pub fn slots(self) -> Vec<Slot> {
        let mut y = 0.0;
        let mut slots = Vec::new();
        self.changes.with(|changes| {
            for staged in [false, true] {
                let side = if staged { "staged" } else { "unstaged" };
                slots.push(Slot {
                    key: format!("head:{side}"),
                    kind: SlotKind::Head(staged),
                    y,
                });
                y += HEAD_ROW;
                let mut any = false;
                for change in changes.iter().filter(|c| c.has(staged)) {
                    let path = &change.file.path;
                    let key = if change.primary_staged == staged || !change.has(!staged) {
                        path.clone()
                    } else {
                        format!("{path}\u{1}{side}")
                    };
                    let entry = Entry {
                        path: path.clone(),
                        staged,
                    };
                    slots.push(Slot {
                        key,
                        kind: SlotKind::File(entry),
                        y,
                    });
                    y += FILE_ROW;
                    any = true;
                }
                if !any {
                    slots.push(Slot {
                        key: format!("empty:{side}"),
                        kind: SlotKind::Empty(staged),
                        y,
                    });
                    y += FILE_ROW;
                }
                y += LIST_GAP;
            }
        });
        slots
    }

    fn set_hunks(self, path: &str, set: impl Fn(&mut Vec<bool>)) {
        self.changes.update(|changes| {
            if let Some(change) = changes.iter_mut().find(|c| c.file.path == path) {
                set(&mut change.staged);
                settle(change);
            }
        });
        self.keep_pick();
    }

    pub fn stage(self, path: &str) {
        self.set_hunks(path, |hunks| hunks.iter_mut().for_each(|h| *h = true));
    }

    pub fn unstage(self, path: &str) {
        self.set_hunks(path, |hunks| hunks.iter_mut().for_each(|h| *h = false));
    }

    pub fn toggle_hunk(self, path: &str, hunk: usize) {
        self.set_hunks(path, |hunks| {
            if let Some(h) = hunks.get_mut(hunk) {
                *h = !*h;
            }
        });
    }

    /// Moves `entry`'s file to the other list. The selection goes on to the next file of the
    /// list it was in, so Space can walk down a list staging file after file.
    pub fn toggle(self, entry: &Entry) {
        let list = self.entries(entry.staged);
        let at = list.iter().position(|e| e == entry);
        let was_picked = self.picked.with_untracked(|p| p.as_ref() == Some(entry));
        if entry.staged {
            self.unstage(&entry.path);
        } else {
            self.stage(&entry.path);
        }
        if let (true, Some(at)) = (was_picked, at) {
            let left = self.entries(entry.staged);
            let next = left.get(at).or_else(|| left.last()).cloned();
            if next.is_some() {
                self.picked.set(next);
            }
        }
    }

    pub fn stage_all(self) {
        self.changes.update(|changes| {
            for change in changes.iter_mut() {
                change.staged.iter_mut().for_each(|h| *h = true);
                settle(change);
            }
        });
        self.keep_pick();
    }

    pub fn unstage_all(self) {
        self.changes.update(|changes| {
            for change in changes.iter_mut() {
                change.staged.iter_mut().for_each(|h| *h = false);
                settle(change);
            }
        });
        self.keep_pick();
    }

    /// After the lists change, keeps the selection on the same file, in whichever list still
    /// has it.
    fn keep_pick(self) {
        let Some(picked) = self.picked.get_untracked() else {
            return;
        };
        let Some(change) = self
            .changes
            .with_untracked(|c| c.iter().find(|c| c.file.path == picked.path).cloned())
        else {
            self.picked.set(None);
            return;
        };
        if !change.has(picked.staged) {
            self.picked.set(Some(Entry {
                path: picked.path,
                staged: !picked.staged,
            }));
        }
    }

    /// Every file of both lists, in order: what the arrow keys walk.
    fn walk(self) -> Vec<Entry> {
        let mut all = self.entries(false);
        all.extend(self.entries(true));
        all
    }

    pub fn step_pick(self, by: isize) {
        let all = self.walk();
        if all.is_empty() {
            return;
        }
        let at = self
            .picked
            .get_untracked()
            .and_then(|p| all.iter().position(|e| *e == p));
        let next = match at {
            Some(at) => at.saturating_add_signed(by).min(all.len() - 1),
            None if by < 0 => all.len() - 1,
            None => 0,
        };
        self.picked.set(Some(all[next].clone()));
    }

    /// Records whether the mounted row `node` shows the picked file.
    pub fn mark_pick(self, node: NodeRef, picked: bool) {
        let named = self.picked_row.get_untracked() == Some(node);
        if picked && !named {
            self.picked_row.set(Some(node));
        } else if !picked && named {
            self.picked_row.set(None);
        }
    }
}
