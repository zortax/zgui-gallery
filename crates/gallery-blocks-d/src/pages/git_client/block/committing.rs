use std::sync::Arc;

use zgui::prelude::*;

use super::commit::{Commit, object_hash};
use super::data::ME;
use super::diff::FileDiff;

use super::repo::Repo;

/// How long a summary line should be, and how long any line may be.
pub const SUMMARY_SOFT: usize = 50;
pub const LINE_HARD: usize = 72;

/// Writing commits.
impl Repo {
    /// The message's first line, tracked.
    pub fn summary(self) -> String {
        self.message
            .with(|m| m.lines().next().unwrap_or("").trim_end().to_owned())
    }

    /// How many characters the summary has, tracked.
    pub fn summary_len(self) -> usize {
        self.message
            .with(|m| m.lines().next().unwrap_or("").trim_end().chars().count())
    }

    /// Whether the composer can commit now, tracked.
    pub fn can_commit(self) -> bool {
        let staged = self.count(true) > 0;
        !self.summary().trim().is_empty() && (staged || self.amend.get()) && !self.busy()
    }

    /// Whether the commit amend would rewrite is already on its upstream, tracked.
    pub fn amend_rewrites_published(self) -> bool {
        self.head_ahead_behind()
            .is_some_and(|(ahead, _)| ahead == 0)
    }

    /// Replaces the composer's text, as one step its undo can take back.
    pub(super) fn set_message(self, text: &str) {
        self.draft.with_value(|draft| {
            draft.apply(vec![(0..draft.len_bytes(), text.to_owned())]);
        });
        self.message.set(text.to_owned());
    }

    /// Turns amending on or off. Turning it on with an empty composer brings back the message
    /// of the commit it will replace, as `git commit --amend` does.
    pub fn set_amend(self, on: bool) {
        self.amend.set(on);
        if !on || !self.message.with_untracked(|m| m.trim().is_empty()) {
            return;
        }
        let Some(head) = self.head_tip_untracked().and_then(|tip| self.find(&tip)) else {
            return;
        };
        let text = if head.body.is_empty() {
            head.subject
        } else {
            format!("{}\n\n{}", head.subject, head.body)
        };
        self.set_message(&text);
    }

    /// Commits the staged hunks with the composer's message, or replaces the last commit with
    /// them when amending.
    pub fn commit(self) {
        if !self.can_commit_untracked() {
            return;
        }
        let message = self.message.get_untracked();
        let (subject, body) = match message.split_once('\n') {
            Some((subject, body)) => (subject.trim_end().to_owned(), body.trim().to_owned()),
            None => (message.trim_end().to_owned(), String::new()),
        };
        let staged: Vec<Arc<FileDiff>> = self.changes.with_untracked(|changes| {
            changes
                .iter()
                .filter(|c| c.has(true))
                .map(|c| Arc::new(c.file.subset(|i| c.staged[i])))
                .collect()
        });
        let head = self.head.get_untracked();
        let Some(tip) = self.head_tip_untracked() else {
            return;
        };
        let amending = self.amend.get_untracked();
        let replaced = amending.then(|| self.find(&tip)).flatten();
        let (parents, mut files) = match &replaced {
            Some(old) => (old.parents.clone(), old.files.to_vec()),
            None => (vec![tip.clone()], Vec::new()),
        };
        files.retain(|f| !staged.iter().any(|s| s.path == f.path));
        files.extend(staged.iter().cloned());
        files.sort_by(|a, b| a.path.cmp(&b.path));
        let time = self.next_minute();
        let commit = Commit {
            hash: object_hash(&[&subject, &body, &parents.join(" "), &time.to_string()]),
            parents,
            author: ME,
            time,
            subject,
            body,
            files: files.into(),
        };
        let short = commit.short().to_owned();
        let hash = commit.hash.clone();

        self.changes.update(|changes| {
            for change in changes.iter_mut() {
                let file = change.file.subset(|i| !change.staged[i]);
                change.file = Arc::new(file);
                change.staged.retain(|s| !*s);
                change.primary_staged = false;
            }
            changes.retain(|c| !c.staged.is_empty());
        });
        self.picked.set(self.entries(false).first().cloned());
        let drop_old = replaced.is_some() && !self.still_needed(&tip, &head);
        self.commits.update(|commits| {
            if drop_old {
                commits.retain(|c| c.hash != tip);
            }
            commits.insert(0, commit);
        });
        if !drop_old {
            self.hold_rows(1);
        }
        self.move_branch(&head, &hash);
        self.select(&hash);
        self.set_message("");
        self.amend.set(false);
        let verb = if amending { "Amended" } else { "Committed" };
        let text = format!("{verb} {short} on {head}");
        self.announce(&text, false);
        self.tone.set(super::repo::Tone::Done);
        self.phase.set(text);
    }

    fn can_commit_untracked(self) -> bool {
        let summary = self
            .message
            .with_untracked(|m| m.lines().next().unwrap_or("").trim().is_empty());
        let staged = self
            .changes
            .with_untracked(|c| c.iter().any(|c| c.has(true)));
        !summary && (staged || self.amend.get_untracked()) && !self.busy_now()
    }

    /// Whether anything besides the checked-out branch still needs `hash`: a child commit, or
    /// another ref. An amended commit that nothing needs leaves the history.
    fn still_needed(self, hash: &str, head: &str) -> bool {
        let child = self
            .commits
            .with_untracked(|c| c.iter().any(|c| c.parents.iter().any(|p| p == hash)));
        let branch = self
            .branches
            .with_untracked(|b| b.iter().any(|b| b.tip == hash && b.name != head));
        let remote = self
            .remote_refs
            .with_untracked(|r| r.iter().any(|(_, tip)| tip == hash));
        let tag = self
            .tags
            .with_untracked(|t| t.iter().any(|(_, tip)| tip == hash));
        child || branch || remote || tag
    }
}
